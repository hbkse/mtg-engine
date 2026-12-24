use crate::helpers::*;
use crate::ids::CULTIVATOR_COLOSSUS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Cultivator Colossus: Trample
// Cultivator Colossus's power and toughness are each equal to the number of lands you control.
// When this creature enters, you may put a land card from your hand onto the battlefield tapped. If you do, draw a card and repeat this process.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(CULTIVATOR_COLOSSUS, "Cultivator Colossus", "{4}{G}{G}{G}", &["Plant", "Beast"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        }))
        .with_ability(
            Ability::when_enters(Effect::RepeatWhile {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::SetX(Amount::named("taken")),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::X,
                            n: 1,
                        },
                        Effect::draw(1),
                    ),
                ])),
                condition: Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 1,
                },
            })
            .with_text("When this creature enters, you may put a land card from your hand onto the battlefield tapped. If you do, draw a card and repeat this process."),
        )
}
