use crate::helpers::*;
use crate::ids::VIASHINO_HERETIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Viashino Heretic: {1}{R}, {T}: Destroy target artifact. This creature deals damage to that artifact's controller equal to the artifact's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VIASHINO_HERETIC, "Viashino Heretic", "{2}{R}", &["Lizard"], 1, 3)
.with_ability(Ability::activated(vec![mana("{1}{R}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))], Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)), amount: Amount::Quantity { of: Objects::Target(0), what: Quantity::ManaValue } }])).with_text("{1}{R}, {T}: Destroy target artifact. This creature deals damage to that artifact's controller equal to the artifact's mana value."))
}
