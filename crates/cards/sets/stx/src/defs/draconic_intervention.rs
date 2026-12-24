use crate::ids::DRACONIC_INTERVENTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Draconic Intervention: As an additional cost to cast this spell, exile an instant or sorcery card from your graveyard.
// Draconic Intervention deals X damage to each non-Dragon creature, where X is the exiled card's mana value. If a creature dealt damage this way would die this turn, exile it instead.
// Exile Draconic Intervention.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRACONIC_INTERVENTION, "Draconic Intervention", "{2}{R}{R}")
        .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
            ObjectFilter::card_in_graveyard().you_own().any_type(&[
                mtg_engine_core::card::CardType::Instant,
                mtg_engine_core::card::CardType::Sorcery,
            ]),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature().not_subtype("Dragon")),
                    amount: Amount::Aggregate {
                        over: Objects::PaidForCost,
                        what: Aggregate::TotalManaValue,
                    },
                }
                .named("damaged"),
                // Rule 120.3: the creatures the damage was dealt to.
                Effect::exile_instead_of_dying(Objects::Matching(
                    ObjectFilter::creature().among(Objects::named("damaged")),
                )),
                Effect::exile(Objects::This),
            ]),
        )
}
