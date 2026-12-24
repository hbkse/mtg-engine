use crate::ids::UNDERWORLD_FIRES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Underworld Fires: Underworld Fires deals 1 damage to each creature and each planeswalker. If a permanent dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    let affected = || ObjectFilter::creature().with_type(CardType::Planeswalker);
    CardDefinition::sorcery(UNDERWORLD_FIRES, "Underworld Fires", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(affected()),
                amount: Amount::Fixed(1),
            }
            .named("damaged"),
            Effect::exile_instead_of_dying(Objects::Matching(
                affected().among(Objects::named("damaged")),
            )),
        ]),
    )
}
