use takumi::{
    GlobalContext,
    layout::{
        Viewport,
        node::{ContainerNode, NodeKind, TextNode},
        style::{
            AlignItems, Angle, BackgroundImage, BackgroundImages, Color, CssValue, FontWeight,
            GradientStop, JustifyContent, LengthUnit, LinearGradient, StopPosition, Style,
        },
    },
    rendering::render,
};

fn main() {
    let node = NodeKind::Container(ContainerNode {
        children: Some(vec![NodeKind::Text(TextNode {
            text: "GD".to_string(),
            style: Style {
                font_size: CssValue::Value(Some(LengthUnit::Rem(12f32))),
                color: CssValue::Value(Color([255, 255, 255, 255])),
                font_weight: CssValue::Value(FontWeight::from(600.0)),
                ..Style::default()
            },
        })]),
        style: Style {
            background_image: CssValue::Value(Some(BackgroundImages(
                vec![BackgroundImage::Linear(LinearGradient {
                    angle: Angle::new(135.0),
                    stops: vec![
                        GradientStop::ColorHint {
                            color: Color([0x55, 0xEF, 0xC4, 0xFF]),
                            hint: Some(StopPosition(LengthUnit::Percentage(0.0))),
                        },
                        GradientStop::ColorHint {
                            color: Color([0x00, 0xB8, 0x94, 0xFF]),
                            hint: Some(StopPosition(LengthUnit::Percentage(100.0))),
                        },
                    ]
                    .into(),
                })]
                .into(),
            ))),
            width: CssValue::Value(LengthUnit::Rem(32.0)),
            height: CssValue::Value(LengthUnit::Rem(32.0)),
            align_items: CssValue::Value(Some(AlignItems::Center)),
            justify_content: CssValue::Value(Some(JustifyContent::Center)),
            ..Style::default()
        },
    });

    let context = GlobalContext::default();

    let viewport = Viewport::new(512, 512);

    context.font_context.load_and_store(include_bytes!("../MapleMonoNormalNL-NF-CN-Regular.ttf"), None, None).unwrap();

    let image = render(viewport, &context, node).unwrap();

    image.save("gradient.png").unwrap();
}
