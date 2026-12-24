use crate::ids::BOTTLE_GOLEMS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Bottle Golems: Trample
// When this creature dies, you gain life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOTTLE_GOLEMS, "Bottle Golems", "{4}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
        // Its power as it last existed on the battlefield (rule 603.10a).
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("When this creature dies, you gain life equal to its power."),
        )
}
