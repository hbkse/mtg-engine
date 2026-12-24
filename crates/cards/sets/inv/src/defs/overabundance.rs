use crate::ids::OVERABUNDANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Overabundance: Whenever a player taps a land for mana, that player adds one mana of any type that land produced, and this enchantment deals 1 damage to the player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OVERABUNDANCE, "Overabundance", "{1}{R}{G}").with_ability(
        // Rule 605.1b: it could add mana, so it's a triggered mana ability.
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::Triggering,
                    effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Whenever a player taps a land for mana, that player adds one mana of any type that land produced, and this enchantment deals 1 damage to the player."),
    )
}
