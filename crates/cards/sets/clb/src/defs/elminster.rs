use crate::helpers::*;
use crate::ids::ELMINSTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Elminster: Whenever you scry, the next instant or sorcery spell you cast this turn costs {X} less to cast, where X is the number of cards looked at while scrying this way.
// +2: Draw a card, then scry 2.
// −3: Exile the top card of your library. Create a number of 1/1 blue Faerie Dragon creature tokens with flying equal to that card's mana value.
// Elminster can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(ELMINSTER, "Elminster", "{3}{W}{U}", "Elminster", 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::scries(Who::You),
                vec![],
                // Rules 608.2h / 611.2f: X is fixed as the ability resolves.
                Effect::NextSpellThisTurn {
                    spells: instant_or_sorcery_spell(),
                    ability: Box::new(Ability::CostsLessBy(Amount::EventAmount)),
                },
            )
            .with_text("Whenever you scry, the next instant or sorcery spell you cast this turn costs {X} less to cast, where X is the number of cards looked at while scrying this way."),
        )
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::seq(vec![Effect::draw(1), Effect::scry(2)]),
            )
            .with_text("+2: Draw a card, then scry 2."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("clb", token_ids::FAERIE_DRAGON),
                        Amount::Quantity {
                            of: Objects::named("exiled"),
                            what: Quantity::ManaValue,
                        },
                    ),
                ]),
            )
            .with_text("−3: Exile the top card of your library. Create a number of 1/1 blue Faerie Dragon creature tokens with flying equal to that card's mana value."),
        )
}
