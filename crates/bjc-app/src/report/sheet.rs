// BoltJointCheck - crates/bjc-app/src/report/sheet.rs
// A4 pages of the report: text, lines and the PDF document behind them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Positions are millimetres from the upper left corner of the page; font
//! sizes are points. The typeface is the one of the window, so the report
//! needs no font file next to the program.

use std::io::Cursor;

use printpdf::lopdf;
use printpdf::{
    Color, ColorBits, ColorSpace, CustomPdfConformance, Greyscale, Image, ImageTransform,
    ImageXObject, IndirectFontRef, Line, Mm, PdfConformance, PdfDocument, PdfDocumentReference,
    PdfLayerReference, Point, Px, Rgb,
};
use ttf_parser::Face;

use super::raster::Raster;
use super::ReportError;
use crate::markup::{runs, Run};

pub const PAGE_WIDTH: f32 = 210.0;
pub const PAGE_HEIGHT: f32 = 297.0;
const MM_PER_POINT: f32 = 25.4 / 72.0;
const MM_PER_INCH: f32 = 25.4;
/// Resolution that the natural size of a picture refers to.
const DPI: f32 = 300.0;
const LAYER_NAME: &str = "content";
const TYPEFACE: &[u8] = epaint_default_fonts::UBUNTU_LIGHT;
/// Stands in for a character that the typeface does not hold.
const REPLACEMENT: char = '?';

fn face() -> Face<'static> {
    Face::parse(TYPEFACE, 0).expect("the built-in typeface is a valid font")
}

/// The text with every character the typeface does not hold replaced.
pub fn printable(text: &str) -> String {
    let face = face();
    let known = |character: char| character == ' ' || face.glyph_index(character).is_some();
    text.chars()
        .map(|character| {
            if known(character) {
                character
            } else {
                REPLACEMENT
            }
        })
        .collect()
}

pub struct Sheet {
    document: PdfDocumentReference,
    font: IndirectFontRef,
    face: Face<'static>,
    pages: Vec<PdfLayerReference>,
}

impl Sheet {
    /// Document with one empty page.
    pub fn new(title: &str) -> Result<Sheet, ReportError> {
        let (document, page, layer) =
            PdfDocument::new(title, Mm(PAGE_WIDTH), Mm(PAGE_HEIGHT), LAYER_NAME);
        // A plain document: it claims no prepress or archive standard.
        let plain = CustomPdfConformance {
            requires_icc_profile: false,
            requires_xmp_metadata: false,
            ..Default::default()
        };
        let document = document
            .with_conformance(PdfConformance::Custom(plain))
            .with_creator(title)
            .with_producer(title);
        let font = document
            .add_external_font(Cursor::new(TYPEFACE))
            .map_err(|error| ReportError::Document(error.to_string()))?;
        let first = document.get_page(page).get_layer(layer);
        Ok(Sheet {
            document,
            font,
            face: face(),
            pages: vec![first],
        })
    }

    pub fn add_page(&mut self) {
        let (page, layer) = self
            .document
            .add_page(Mm(PAGE_WIDTH), Mm(PAGE_HEIGHT), LAYER_NAME);
        self.pages
            .push(self.document.get_page(page).get_layer(layer));
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    fn plain_width(&self, text: &str, size: f32) -> f32 {
        let advance = |character: char| {
            let glyph = self.face.glyph_index(character)?;
            self.face.glyph_hor_advance(glyph)
        };
        let units: f32 = text.chars().filter_map(advance).map(f32::from).sum();
        units / f32::from(self.face.units_per_em()) * size * MM_PER_POINT
    }

    /// Width of the text in millimetres, with its subscripts and superscripts.
    pub fn width(&self, text: &str, size: f32) -> f32 {
        let width = |run: &Run| self.plain_width(&run.text, size * run.level.scale());
        runs(text).iter().map(width).sum()
    }

    /// Height of a line of text in millimetres.
    pub fn line_height(size: f32) -> f32 {
        1.38 * size * MM_PER_POINT
    }

    /// Writes text on the page with the index `page`; `top` is the upper edge
    /// of its line. Subscripts and superscripts are set smaller and shifted.
    pub fn text_on(&self, page: usize, text: &str, size: f32, left: f32, top: f32) {
        let ascent = f32::from(self.face.ascender()) / f32::from(self.face.units_per_em());
        let baseline = top + ascent * size * MM_PER_POINT;
        let mut left = left;
        for run in runs(text) {
            let run_size = size * run.level.scale();
            let lifted = baseline - run.level.rise() * size * MM_PER_POINT;
            self.pages[page].use_text(
                printable(&run.text),
                run_size,
                Mm(left),
                Mm(PAGE_HEIGHT - lifted),
                &self.font,
            );
            left += self.plain_width(&run.text, run_size);
        }
    }

    /// Writes text on the last page.
    pub fn text(&self, text: &str, size: f32, left: f32, top: f32) {
        self.text_on(self.pages.len() - 1, text, size, left, top);
    }

    /// Sets the colour of the text and the lines that follow on the last
    /// page, as red, green and blue from 0 to 1; none is black.
    pub fn colour(&self, rgb: Option<[f32; 3]>) {
        let layer = &self.pages[self.pages.len() - 1];
        let colour = match rgb {
            Some([red, green, blue]) => Color::Rgb(Rgb::new(red, green, blue, None)),
            None => Color::Greyscale(Greyscale::new(0.0, None)),
        };
        layer.set_fill_color(colour.clone());
        layer.set_outline_color(colour);
    }

    /// Puts a picture on the last page: its upper left corner and its size.
    pub fn image(&self, raster: &Raster, corner: [f32; 2], size: [f32; 2]) {
        let image = ImageXObject {
            width: Px(raster.width),
            height: Px(raster.height),
            color_space: ColorSpace::Rgb,
            bits_per_component: ColorBits::Bit8,
            interpolate: false,
            image_data: raster.bytes.clone(),
            image_filter: None,
            smask: None,
            clipping_bbox: None,
        };
        let natural = [raster.width, raster.height].map(|side| side as f32 * MM_PER_INCH / DPI);
        let layer = self.pages[self.pages.len() - 1].clone();
        Image::from(image).add_to_layer(
            layer,
            ImageTransform {
                translate_x: Some(Mm(corner[0])),
                translate_y: Some(Mm(PAGE_HEIGHT - corner[1] - size[1])),
                scale_x: Some(size[0] / natural[0]),
                scale_y: Some(size[1] / natural[1]),
                dpi: Some(DPI),
                rotate: None,
            },
        );
    }

    /// Draws a line through the points on the last page in the colour
    /// that `colour` set.
    pub fn stroke_coloured(&self, points: &[[f32; 2]], thickness: f32) {
        let layer = &self.pages[self.pages.len() - 1];
        layer.set_outline_thickness(thickness);
        let corner =
            |point: &[f32; 2]| (Point::new(Mm(point[0]), Mm(PAGE_HEIGHT - point[1])), false);
        layer.add_line(Line {
            points: points.iter().map(corner).collect(),
            is_closed: true,
        });
    }

    /// Draws a line through the points on the last page. `shade` runs from 0,
    /// black, to 1, white; `thickness` is given in points.
    pub fn stroke(&self, points: &[[f32; 2]], closed: bool, thickness: f32, shade: f32) {
        let layer = &self.pages[self.pages.len() - 1];
        layer.set_outline_color(Color::Greyscale(Greyscale::new(shade, None)));
        layer.set_outline_thickness(thickness);
        let corner =
            |point: &[f32; 2]| (Point::new(Mm(point[0]), Mm(PAGE_HEIGHT - point[1])), false);
        layer.add_line(Line {
            points: points.iter().map(corner).collect(),
            is_closed: closed,
        });
    }

    /// The document as bytes. The writer marks every document as a prepress
    /// file with an output intent; both marks are taken out again, and the
    /// streams are compressed.
    pub fn finish(self) -> Result<Vec<u8>, ReportError> {
        let failed = |error: lopdf::Error| ReportError::Document(error.to_string());
        let written = self
            .document
            .save_to_bytes()
            .map_err(|error| ReportError::Document(error.to_string()))?;
        let mut plain = lopdf::Document::load_mem(&written).map_err(failed)?;
        let info = plain
            .trailer
            .get(b"Info")
            .and_then(lopdf::Object::as_reference);
        if let Ok(info) = info.and_then(|id| plain.get_dictionary_mut(id)) {
            info.remove(b"GTS_PDFXVersion");
        }
        plain
            .catalog_mut()
            .map_err(failed)?
            .remove(b"OutputIntents");
        plain.compress();
        let mut bytes = Vec::new();
        plain
            .save_to(&mut bytes)
            .map_err(|error| ReportError::Document(error.to_string()))?;
        Ok(bytes)
    }
}
