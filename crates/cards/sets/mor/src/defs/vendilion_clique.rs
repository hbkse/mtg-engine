use crate::ids::VENDILION_CLIQUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vendilion Clique: Flash
// Flying
// When Vendilion Clique enters, look at target player's hand. You may choose a nonland card from it. If you do, that player reveals the chosen card, puts it on the bottom of their library, then draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENDILION_CLIQUE,
        "Vendilion Clique",
        "{1}{U}{U}",
        &["Faerie", "Wizard"],
        3,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BottomOfLibraryAnyOrder,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("When Vendilion Clique enters, look at target player's hand. You may choose a nonland card from it. If you do, that player reveals the chosen card, puts it on the bottom of their library, then draws a card."),
    )
}
