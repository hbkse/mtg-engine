use crate::ids::DEVASTATING_DREAMS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Devastating Dreams: As an additional cost to cast this spell, discard X cards at random.
// Each player sacrifices X lands of their choice. Devastating Dreams deals X damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVASTATING_DREAMS, "Devastating Dreams", "{R}{R}")
        // Rules 107.3a / 601.2b: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::DiscardXAtRandom))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::X,
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::X,
                },
            ]),
        )
}
