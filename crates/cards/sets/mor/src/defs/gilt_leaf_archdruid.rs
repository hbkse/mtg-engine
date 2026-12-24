use crate::ids::GILT_LEAF_ARCHDRUID;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gilt-Leaf Archdruid: Whenever you cast a Druid spell, you may draw a card.
// Tap seven untapped Druids you control: Gain control of all lands target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILT_LEAF_ARCHDRUID,
        "Gilt-Leaf Archdruid",
        "{3}{G}{G}",
        &["Elf", "Druid"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Druid")),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever you cast a Druid spell, you may draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![// Rule 109.2: any Druid permanent.
            Cost::tap_matching(ObjectFilter::permanent()
                    .subtype("Druid")
                    .you_control()
                    .tapped(false), 7)],
            vec![TargetSpec::player()],
            // No duration (611.2a): you keep them until something changes it.
            Effect::GainControl {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by_target(0),
                ),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("Tap seven untapped Druids you control: Gain control of all lands target player controls."),
    )
}
