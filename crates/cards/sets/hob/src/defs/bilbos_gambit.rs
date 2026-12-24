use crate::ids::BILBOS_GAMBIT;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bilbo's Gambit: Gift a Treasure (You may promise an opponent a gift as you cast this spell. If you do, they create a Treasure token before its other effects. It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Return target spell to its owner's hand. If the gift was promised, players can't cast spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BILBOS_GAMBIT, "Bilbo's Gambit", "{1}{W}")
        .gift(Gift::Treasure)
        .spell(
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::when(
                    Condition::GiftPromised,
                    Effect::grant_player_abilities(vec![Ability::Static(
                        StaticAbility::CantCast {
                            spells: ObjectFilter::spell(),
                            casters: Who::Any,
                        },
                    )]),
                ),
            ]),
        )
}
