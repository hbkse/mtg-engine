use crate::ids::FODDER_LAUNCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fodder Launch: As an additional cost to cast this spell, sacrifice a Goblin.
// Target creature gets -5/-5 until end of turn. Fodder Launch deals 5 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FODDER_LAUNCH, "Fodder Launch", "{3}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Goblin"])
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().subtype("Goblin"),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, -5, -5),
                // Its controller as it is, or last was (608.2h).
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(5),
                },
            ]),
        )
}
