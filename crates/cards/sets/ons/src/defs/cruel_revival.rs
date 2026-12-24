use crate::ids::CRUEL_REVIVAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cruel Revival: Destroy target non-Zombie creature. It can't be regenerated. Return up to one target Zombie card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUEL_REVIVAL, "Cruel Revival", "{4}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().not_subtype("Zombie")),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Zombie"),
            )
            .optional()
            .separate_word(),
        ],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(1)),
        ]),
    )
}
