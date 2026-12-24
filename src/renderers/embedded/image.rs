use embedded_graphics::{
    image::{Image, ImageDrawable},
    prelude::{Dimensions, PixelColor},
};

use crate::{
    commands::RenderCommand,
    elements::KaolinElement,
    style::{
        KaolinColor,
        sizing::{Sizing, SizingDimensions},
    },
    utils::floats::{Float, PositiveFinite},
};

/// Implementation of KaolinElement for embedded-graphics Image
///
/// This allows you to use embedded-graphics images as elements within a Kaolin layout.
/// See [`KaolinScope::with_element`](crate::kaolin::scope::KaolinScope::with_element) for more details.
impl<'frame, Color, I> KaolinElement<Color, Image<'frame, I>> for Image<'frame, I>
where
    Color: PixelColor + Default + KaolinColor + From<<Color as PixelColor>::Raw>,
    I: ImageDrawable<Color = Color> + Clone,
{
    fn get_sizing_dimensions(&self) -> (SizingDimensions, SizingDimensions) {
        let size = self.bounding_box().size;
        (
            Sizing::Fixed(PositiveFinite::from(size.width)).into(),
            Sizing::Fixed(PositiveFinite::from(size.height)).into(),
        )
    }

    fn render(
        &self,
        offsets: (Float, Float),
        size: (Float, Float),
        _index: usize,
        _inherited_color: Color,
    ) -> RenderCommand<'_, Color, Image<'frame, I>> {
        RenderCommand::Custom {
            x: offsets.0,
            y: offsets.1,
            width: size.0,
            height: size.1,
            data: self.clone(),
        }
    }
}
