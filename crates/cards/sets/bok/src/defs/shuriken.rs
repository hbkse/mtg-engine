use crate::ids::SHURIKEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Shuriken: Equipped creature has "{T}, Unattach Shuriken: Shuriken deals 2 damage to target creature. That creature's controller gains control of Shuriken unless it was unattached from a Ninja."
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let shuriken = || ObjectFilter::permanent().granting_source();
    CardDefinition::artifact(SHURIKEN, "Shuriken", "{1}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(
    Ability::activated(vec![Cost::Tap, Cost::Unattach(shuriken())], vec![TargetSpec::creature()], Effect::seq(vec![
        Effect::DealDamage { from: Objects::Matching(shuriken()), to: DamageTo::Target(0), amount: Amount::Fixed(2) },
        Effect::when(Condition::Not(Box::new(Condition::Matches { what: Objects::This, filter: ObjectFilter::permanent().subtype("Ninja") })),
            Effect::GainControl { what: Objects::Matching(shuriken()), player: PlayerRef::ControllerOfTarget(0), until_end_of_turn: false }),
    ])).with_text("{T}, Unattach Shuriken: Shuriken deals 2 damage to target creature. That creature's controller gains control of Shuriken unless it was unattached from a Ninja.")) }))
}
