use crate::helpers::*;
use crate::ids::KEEPER_OF_THE_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Keeper of the Dead: {B}, {T}: Choose target opponent who has at least two fewer creature cards in their graveyard than you do as you activate this ability. Destroy target nonblack creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_THE_DEAD,
        "Keeper of the Dead",
        "{B}{B}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![
                TargetSpec::opponent_who_as_chosen(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .you_control(),
                        )),
                        Box::new(count(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .controlled_by_that_player(),
                        )),
                    ),
                    n: 2,
                }),
                TargetSpec::object(
                    ObjectFilter::creature()
                        .not_color(Color::Black)
                        .controlled_by_target(0),
                ),
            ],
            Effect::Destroy(Objects::Target(1)),
        )
        .with_text("{B}, {T}: Choose target opponent who has at least two fewer creature cards in their graveyard than you do as you activate this ability. Destroy target nonblack creature that player controls."),
    )
}
