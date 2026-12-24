use crate::helpers::*;
use crate::ids::PARDIC_DRAGON;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pardic Dragon: Flying
// {R}: This creature gets +1/+0 until end of turn.
// Suspend 2—{R}{R} (Rather than cast this card from your hand, you may pay {R}{R} and exile it with two time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
// Whenever an opponent casts a spell, if this card is suspended, that player may put a time counter on this card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARDIC_DRAGON, "Pardic Dragon", "{4}{R}{R}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{R}"))],
                vec![],
                Effect::pump_self(1, 0),
            )
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
        )
        .suspend(2, "{R}{R}")
        .with_ability(
            Ability::triggered_in_exile(
                Trigger::casts(Who::Opponent, ObjectFilter::spell()),
                Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::suspended(),
                }),
                vec![],
                // Rule 608.2d: the casting opponent makes the choice.
                Effect::ChosenBy {
                    chooser: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::time(),
                            count: Amount::Fixed(1),
                        }),
                    }),
                },
            )
            .with_text("Whenever an opponent casts a spell, if this card is suspended, that player may put a time counter on this card."),
        )
}
