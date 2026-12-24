use crate::helpers::*;
use crate::ids::CHANDRA_LEGACY_OF_FIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Chandra, Legacy of Fire: At the beginning of your end step, Chandra deals X damage to each opponent, where X is the number of planeswalkers you control.
// +1: Add {R} for each planeswalker you control.
// 0: Remove a loyalty counter from each of any number of permanents you control. Exile that many cards from the top of your library. You may play them this turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(CHANDRA_LEGACY_OF_FIRE, "Chandra, Legacy of Fire", "{4}{R}", "Chandra", 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: count(planeswalkers_you_control()),
                },
            )
            .with_text("At the beginning of your end step, Chandra deals X damage to each opponent, where X is the number of planeswalkers you control."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::produce(ManaProduce::Per {
                    mana: ManaType::Red,
                    filter: planeswalkers_you_control(),
                }),
            )
            .with_text("+1: Add {R} for each planeswalker you control."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![
                    Effect::choose_any_number(
                        PlayerRef::Controller,
                        ObjectFilter::permanent()
                            .you_control()
                            .with_counter(CounterKind::Loyalty),
                    )
                    .named("chosen"),
                    Effect::RemoveCounters {
                        from: Objects::named("chosen"),
                        counter: CounterKind::Loyalty,
                        count: Amount::Fixed(1),
                    }
                    .named("removed"),
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::named("removed")),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("0: Remove a loyalty counter from each of any number of permanents you control. Exile that many cards from the top of your library. You may play them this turn."),
        )
}
