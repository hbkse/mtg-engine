use crate::ids::OMNATH_LOCUS_OF_ALL;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, ManaProduce, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Omnath, Locus of All: If you would lose unspent mana, that mana becomes black instead.
// At the beginning of your first main phase, look at the top card of your library. You may reveal that card if it has three or more colored mana symbols in its mana cost. If you do, add three mana in any combination of its colors and put it into your hand. If you don't reveal it, put it into your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        OMNATH_LOCUS_OF_ALL,
        "Omnath, Locus of All",
        "{W}{U}{B/P}{R}{G}",
        &["Phyrexian", "Elemental"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::LoseUnspentMana { who: Who::You },
        instead: Instead::BecomeMana(ManaType::Black),
    }))
    .with_ability(
        Ability::triggered(
            // Rule 505.1a: the first main phase is the precombat one.
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                // Rules 107.4 / 202.1: three or more colored symbols; the
                // mana (106.1a: of the card's colors) is added as this
                // resolves, not as a mana ability.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: top(),
                            what: Quantity::ColoredManaSymbols,
                        },
                        n: 3,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::Reveal(top()),
                            Effect::produce(ManaProduce::any_combination_of_colors_of(
                                Amount::Fixed(3),
                                ObjectFilter::card_in_library().you_own().top_of_library(),
                            )),
                        ])),
                    },
                ),
                // Revealed or not, it goes to your hand.
                Effect::ReturnToHand(top()),
            ]),
        )
        .with_text("At the beginning of your first main phase, look at the top card of your library. You may reveal that card if it has three or more colored mana symbols in its mana cost. If you do, add three mana in any combination of its colors and put it into your hand. If you don't reveal it, put it into your hand."),
    )
}
