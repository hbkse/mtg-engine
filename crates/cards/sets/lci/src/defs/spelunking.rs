use crate::ids::SPELUNKING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Spelunking: When this enchantment enters, draw a card, then you may put a land card from your hand onto the battlefield. If you put a Cave onto the battlefield this way, you gain 4 life.
// Lands you control enter untapped.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPELUNKING, "Spelunking", "{2}{G}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("taken"),
                        filter: ObjectFilter::permanent().subtype("Cave"),
                    },
                    Effect::gain_life(4),
                ),
            ]))
            .with_text("When this enchantment enters, draw a card, then you may put a land card from your hand onto the battlefield. If you put a Cave onto the battlefield this way, you gain 4 life."),
        )
        .with_ability(Ability::Static(StaticAbility::EntersUntapped {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        }))
}
