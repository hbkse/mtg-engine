use crate::helpers::*;
use crate::ids::SISAYS_INGENUITY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sisay's Ingenuity: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature has "{2}{U}: Target creature becomes the color of your choice until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SISAYS_INGENUITY,
        "Sisay's Ingenuity",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{2}{U}")],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    // Rules 608.2d / 611.2c.
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_color: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text(
                "{2}{U}: Target creature becomes the color of your choice until end of turn.",
            ),
        ),
    }))
}
