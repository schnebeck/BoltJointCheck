// BoltJointCheck - crates/bjc-app/src/report/sheet_shapes.rs
// Pictures and lines on the pages of the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use printpdf::{
    Color, ColorBits, ColorSpace, Greyscale, Image, ImageTransform, ImageXObject, Line, Mm, Point,
    Px,
};

use super::raster::Raster;
use super::sheet::{Sheet, PAGE_HEIGHT};

const MM_PER_INCH: f32 = 25.4;
/// Resolution that the natural size of a picture refers to.
const DPI: f32 = 300.0;

impl Sheet {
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
}
