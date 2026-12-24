use crate::ids::ROWAN_FEARLESS_SPARKMAGE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rowan, Fearless Sparkmage: +1: Up to one target creature gets +3/+0 and gains first strike until end of turn.
// −2: Rowan deals 1 damage to each of up to two target creatures. Those creatures can't block this turn.
// −9: Gain control of all creatures until end of turn. Untap them. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    let all = || Objects::Matching(ObjectFilter::creature());
    CardDefinition::planeswalker(
        ROWAN_FEARLESS_SPARKMAGE,
        "Rowan, Fearless Sparkmage",
        "{3}{R}{R}",
        "Rowan",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::pump(0, 3, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ]),
        )
        .with_text("+1: Up to one target creature gets +3/+0 and gains first strike until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Fixed(1),
                },
                Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
            ]),
        )
        .with_text("−2: Rowan deals 1 damage to each of up to two target creatures. Those creatures can't block this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::seq(vec![
                Effect::GainControl {
                    what: all(),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(all()),
                Effect::gain_keyword(all(), Keyword::Haste),
            ]),
        )
        .with_text("−9: Gain control of all creatures until end of turn. Untap them. They gain haste until end of turn."),
    )
}
