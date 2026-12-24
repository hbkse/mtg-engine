use crate::helpers::{creatures_you_control, mana};
use crate::ids::KRAV_THE_UNREDEEMED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Krav, the Unredeemed: Partner with Regna, the Redeemer (When this creature enters, target player may put Regna into their hand from their library, then shuffle.)
// {B}, Sacrifice X creatures: Target player draws X cards and gains X life. Put X +1/+1 counters on Krav.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAV_THE_UNREDEEMED,
        "Krav, the Unredeemed",
        "{4}{B}",
        &["Demon"],
        3,
        3,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Regna, the Redeemer")
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::SacrificeX(creatures_you_control())],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::X,
                },
                Effect::GainLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::X,
                },
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::X,
                },
            ]),
        )
        .with_text("{B}, Sacrifice X creatures: Target player draws X cards and gains X life. Put X +1/+1 counters on Krav."),
    )
}
