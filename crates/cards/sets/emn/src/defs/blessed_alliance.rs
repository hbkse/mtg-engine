use crate::ids::BLESSED_ALLIANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blessed Alliance: Escalate {2} (Pay this cost for each mode chosen beyond the first.)
// Choose one or more —
// • Target player gains 4 life.
// • Untap up to two target creatures.
// • Target opponent sacrifices an attacking creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLESSED_ALLIANCE, "Blessed Alliance", "{1}{W}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![TargetSpec::player()],
                    Effect::GainLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(4),
                    },
                ),
                (
                    vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                    Effect::Untap(Objects::EachTarget),
                ),
                (
                    vec![TargetSpec::opponent()],
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Target(0),
                        filter: ObjectFilter::creature().attacking(),
                        count: Amount::Fixed(1),
                    },
                ),
            ],
        )
        .choosing_at_least(1)
        .escalate("{2}")
}
