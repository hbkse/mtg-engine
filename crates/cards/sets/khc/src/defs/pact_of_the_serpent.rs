use crate::helpers::*;
use crate::ids::PACT_OF_THE_SERPENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pact of the Serpent: Choose a creature type. Target player draws X cards and loses X life, where X is the number of creatures they control of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PACT_OF_THE_SERPENT, "Pact of the Serpent", "{1}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Rule 608.2d: chosen as it resolves.
            Effect::ChooseCreatureType,
            // Rule 608.2h: X is determined once.
            Effect::call_amount(
                "x",
                count(
                    ObjectFilter::creature()
                        .controlled_by_target(0)
                        .chosen_type(),
                ),
            ),
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::named("x"),
            },
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::named("x"),
            },
        ]),
    )
}
