use crate::helpers::*;
use crate::ids::DIVINE_CONGREGATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Divine Congregation: You gain 2 life for each creature target player controls.
// Suspend 5—{1}{W} (Rather than cast this card from your hand, you may pay {1}{W} and exile it with five time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIVINE_CONGREGATION, "Divine Congregation", "{3}{W}")
        .spell(
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(count(ObjectFilter::creature().controlled_by_target(0))),
                    2,
                ),
            },
        )
        .suspend(5, "{1}{W}")
}
