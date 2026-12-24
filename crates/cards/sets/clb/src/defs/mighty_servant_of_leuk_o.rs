use crate::helpers::*;
use crate::ids::MIGHTY_SERVANT_OF_LEUK_O;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Mighty Servant of Leuk-o: Trample
// Ward—Discard a card.
// Whenever this Vehicle becomes crewed for the first time each turn, if it was crewed by exactly two creatures, it gains "Whenever this creature deals combat damage to a player, draw two cards" until end of turn.
// Crew 4
pub fn card() -> CardDefinition {
    let draw_two = Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::draw(2),
    )
    .with_text("Whenever this creature deals combat damage to a player, draw two cards.");
    CardDefinition::artifact(MIGHTY_SERVANT_OF_LEUK_O, "Mighty Servant of Leuk-o", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::ward_with(
            ResolutionCost::Discard { count: 1 },
            "Discard a card.",
        ))
        .with_ability(
            Ability::triggered_if(
                Trigger::On(
                    EventFilter::new(EventKind::Crewed)
                        .object(ObjectFilter::attached_self())
                        .with(EventPredicate::NthAboutObject(1)),
                ),
                // By the crew ability that made it so (702.122c).
                Condition::AmountEquals {
                    amount: Amount::EventAmount,
                    n: 2,
                },
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::GainAbility(Box::new(draw_two)),
                ),
            )
            .with_text("Whenever this Vehicle becomes crewed for the first time each turn, if it was crewed by exactly two creatures, it gains \"Whenever this creature deals combat damage to a player, draw two cards\" until end of turn."),
        )
        .with_ability(Ability::crew(4))
}
