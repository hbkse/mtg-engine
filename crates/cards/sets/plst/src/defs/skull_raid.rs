use crate::helpers::*;
use crate::ids::SKULL_RAID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Skull Raid: Target opponent discards two cards. If fewer than two cards were discarded this way, you draw cards equal to the difference.
// Foretell {1}{B} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKULL_RAID, "Skull Raid", "{3}{B}")
        .with_ability(Ability::foretell("{1}{B}"))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                discard_for(2, PlayerRef::Target(0)).named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Minus(
                        Box::new(Amount::Fixed(2)),
                        Box::new(Amount::named("discarded")),
                    ),
                },
            ]),
        )
}
