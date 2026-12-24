use crate::ids::CUT_OF_THE_PROFITS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Cut of the Profits: Casualty 3 (As you cast this spell, you may sacrifice a creature with power 3 or greater. When you do, copy this spell.)
// You draw X cards and you lose X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CUT_OF_THE_PROFITS, "Cut of the Profits", "{X}{B}{B}")
        .with_ability(Ability::casualty(3))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        )
}
