use crate::helpers::*;
use crate::ids::MAGOSI_THE_WATERVEIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;

// Magosi, the Waterveil: This land enters tapped.
// {T}: Add {U}.
// {U}, {T}: Put an eon counter on this land. Skip your next turn.
// {T}, Remove an eon counter from this land and return it to its owner's hand: Take an extra turn after this one.
pub fn card() -> CardDefinition {
    let eon = || CounterKind::Named("eon".into());
    CardDefinition::land(MAGOSI_THE_WATERVEIL, "Magosi, the Waterveil")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, eon(), 1),
                    Effect::SkipTurns {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("{U}, {T}: Put an eon counter on this land. Skip your next turn."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: eon(),
                        count: 1,
                    },
                    Cost::ReturnThisToHand,
                ],
                vec![],
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            )
            .with_text("{T}, Remove an eon counter from this land and return it to its owner's hand: Take an extra turn after this one."),
        )
}
