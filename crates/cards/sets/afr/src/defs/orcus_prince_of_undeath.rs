use crate::ids::ORCUS_PRINCE_OF_UNDEATH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Orcus, Prince of Undeath: Flying, trample
// When Orcus enters, choose one —
// • Each other creature gets -X/-X until end of turn. You lose X life.
// • Return up to X target creature cards with total mana value X or less from your graveyard to the battlefield. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::ValueOfX,
    };
    let minus_x = || Amount::Scaled(Box::new(x()), -1);
    CardDefinition::creature(
        ORCUS_PRINCE_OF_UNDEATH,
        "Orcus, Prince of Undeath",
        "{X}{2}{B}{R}",
        &["Demon"],
        5,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::Pump {
                            what: Objects::Matching(ObjectFilter::creature().other()),
                            power: minus_x(),
                            toughness: minus_x(),
                        },
                        Effect::LoseLife {
                            player: PlayerRef::Controller,
                            amount: x(),
                        },
                    ]),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .with_type(CardType::Creature),
                    )
                    .up_to(x())
                    .together(Together::TotalManaValueAtMost(x()))],
                    Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::EachTarget,
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }.named("entered"),
                        Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
                    ]),
                ),
            ],
            false,
        )
        .with_text("When Orcus enters, choose one —\n• Each other creature gets -X/-X until end of turn. You lose X life.\n• Return up to X target creature cards with total mana value X or less from your graveyard to the battlefield. They gain haste until end of turn."),
    )
}
