use crate::helpers::*;
use crate::ids::CLOUDCHASER_KESTREL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Cloudchaser Kestrel: Flying
// When this creature enters, destroy target enchantment.
// {W}: Target permanent becomes white until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDCHASER_KESTREL,
        "Cloudchaser Kestrel",
        "{1}{W}{W}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target enchantment."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::White]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{W}: Target permanent becomes white until end of turn."),
    )
}
