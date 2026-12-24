use crate::ids::SWIFT_WARKITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Swift Warkite: Flying
// When this creature enters, you may put a creature card with mana value 3 or less from your hand or graveyard onto the battlefield. That creature gains haste. Return it to your hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SWIFT_WARKITE, "Swift Warkite", "{4}{B}{R}", &["Dragon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Several(vec![
                            CardSource::HandOf(PlayerRef::Controller),
                            CardSource::GraveyardOf(PlayerRef::Controller),
                        ]),
                        filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                            ObjectFilter::card_in_hand().with_type(CardType::Creature).max_mana_value(3),
                            ObjectFilter::card_in_graveyard().with_type(CardType::Creature).max_mana_value(3),
                        ]),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::gain_ability(Objects::named("taken"), Ability::Keyword(Keyword::Haste)),
                    Effect::Delayed {
                        at: DelayedAt::NextEndStep,
                        effect: Box::new(Effect::ReturnToHand(Objects::named("taken"))),
                        targets: vec![],
                        this_turn: false,
                    },
                ])),
            },
        )
        .with_text("When this creature enters, you may put a creature card with mana value 3 or less from your hand or graveyard onto the battlefield. That creature gains haste. Return it to your hand at the beginning of the next end step."),
    )
}
