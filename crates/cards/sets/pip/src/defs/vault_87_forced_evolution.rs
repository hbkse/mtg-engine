use crate::helpers::*;
use crate::ids::VAULT_87_FORCED_EVOLUTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Vault 87: Forced Evolution: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Gain control of target non-Mutant creature for as long as you control this Saga.
// II — Put a +1/+1 counter on target creature you control. It becomes a Mutant in addition to its other types.
// III — Draw cards equal to the greatest power among Mutants you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(VAULT_87_FORCED_EVOLUTION, "Vault 87: Forced Evolution", "{3}{G}{U}").with_ability(Ability::chapter(&[1], vec![TargetSpec::object(ObjectFilter::creature().not_subtype("Mutant"))], Effect::ForAsLongAs { condition: ForAsLongAs::YouControlSource, effect: Box::new(Effect::GainControl { what: Objects::Target(0), player: PlayerRef::Controller, until_end_of_turn: true }) }).with_text("I — Gain control of target non-Mutant creature for as long as you control this Saga.")).with_ability(Ability::chapter(&[2], vec![TargetSpec::creature().you_control()], Effect::seq(vec![plus_counter(0), Effect::Continuous { what: Objects::Target(0), kind: ContinuousEffectKind::Characteristics(CharacteristicChanges { add_subtypes: strings(&["Mutant"]), ..Default::default() }), until_end_of_turn: false }])).with_text("II — Put a +1/+1 counter on target creature you control. It becomes a Mutant in addition to its other types.")).with_ability(Ability::chapter(&[3], vec![], Effect::DrawCards { player: PlayerRef::Controller, count: Amount::Aggregate { over: Objects::Matching(ObjectFilter::permanent().subtype("Mutant").you_control()), what: Aggregate::GreatestPower } }).with_text("III — Draw cards equal to the greatest power among Mutants you control."))
}
