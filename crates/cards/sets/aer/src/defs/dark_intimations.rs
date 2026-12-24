use crate::helpers::*;
use crate::ids::DARK_INTIMATIONS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dark Intimations: Each opponent sacrifices a creature or planeswalker of their choice, then discards a card. You return a creature or planeswalker card from your graveyard to your hand, then draw a card.
// When you cast a Bolas planeswalker spell, exile this card from your graveyard. That planeswalker enters with an additional loyalty counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DARK_INTIMATIONS, "Dark Intimations", "{2}{U}{B}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: creature_or_planeswalker().controlled_by_that_player(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }.named("chosen"),
                Effect::sacrifice_by(
                    Objects::Matching(creature_or_planeswalker().among(Objects::named("chosen"))),
                    PlayerRef::EachOpponent,
                ),
                discard_for(1, PlayerRef::EachOpponent),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    1,
                ).named("picked"),
                Effect::ReturnToHand(Objects::named("picked")),
                Effect::draw(1),
            ]),
        )
        .with_ability(
            // Rule 113.6k: it works from the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell()
                        .with_type(CardType::Planeswalker)
                        .subtype("Bolas"),
                ),
                None,
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This),
                    Effect::gain_ability(
                        Objects::Triggering,
                        Ability::Static(StaticAbility::EntersWithCounters {
                            filter: ObjectFilter::attached_self(),
                            counter: CounterKind::Loyalty,
                            count: Amount::Fixed(1),
                            condition: None,
                        }),
                    ),
                ]),
            )
            .with_text("When you cast a Bolas planeswalker spell, exile this card from your graveyard. That planeswalker enters with an additional loyalty counter on it."),
        )
}
