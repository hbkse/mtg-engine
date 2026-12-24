use crate::ids::SCROLLSHIFT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scrollshift: Exile up to one target artifact, creature, or enchantment you control, then return it to the battlefield under its owner's control.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCROLLSHIFT, "Scrollshift", "{2}{W}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                    ])
                    .you_control(),
            )
            .optional(),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::draw(1),
        ]),
    )
}
