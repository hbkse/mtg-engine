use crate::helpers::*;
use crate::ids::FORGE_OF_HEROES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Forge of Heroes: {T}: Add {C}.
// {T}: Choose target commander that entered this turn. Put a +1/+1 counter on it if it's a creature and a loyalty counter on it if it's a planeswalker.
pub fn card() -> CardDefinition {
    let it_is = |card_type: CardType| Condition::Matches {
        what: Objects::Target(0),
        filter: ObjectFilter::permanent().with_type(card_type),
    };
    CardDefinition::land(FORGE_OF_HEROES, "Forge of Heroes")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                // Rule 903.3: outside a Commander game no permanent is one.
                vec![TargetSpec::object(
                    ObjectFilter::permanent().commander().entered_zone_this_turn(),
                )],
                Effect::seq(vec![
                    Effect::when(
                        it_is(CardType::Creature),
                        put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                    ),
                    Effect::when(
                        it_is(CardType::Planeswalker),
                        put_counters(Objects::Target(0), CounterKind::Loyalty, 1),
                    ),
                ]),
            )
            .with_text("{T}: Choose target commander that entered this turn. Put a +1/+1 counter on it if it's a creature and a loyalty counter on it if it's a planeswalker."),
        )
}
