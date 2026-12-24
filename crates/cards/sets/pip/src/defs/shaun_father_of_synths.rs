use crate::helpers::*;
use crate::ids::SHAUN_FATHER_OF_SYNTHS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shaun, Father of Synths: Whenever you attack, you may create a tapped and attacking token that's a copy of target attacking legendary creature you control other than Shaun, except it's not legendary and it's a Synth artifact creature in addition to its other types.
// When Shaun leaves the battlefield, exile all Synth tokens you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHAUN_FATHER_OF_SYNTHS, "Shaun, Father of Synths", "{3}{U}{R}", &["Human", "Scientist"], 3, 4).legendary().with_ability(Ability::triggered(Trigger::attack(Who::You, 1), vec![TargetSpec::object(creatures_you_control().attacking().supertype(Supertype::Legendary).other())], Effect::Optional { effect: Box::new(Effect::seq(vec![
 // Rules 707.9b / 110.5b: tapped as it enters, not legendary.
 Effect::CreateTokenCopies { attached_to: None, of: Objects::Target(0), count: Amount::Fixed(1), extra: vec![], extra_subtypes: vec![], player: None, except: CopyExceptions { not_legendary: true, add_types: vec![CardType::Artifact, CardType::Creature], add_subtypes: strings(&["Synth"]), ..Default::default() }, tapped: true }.named("created"),
 // Rule 508.4: attacking, though it was never declared as an attacker.
 Effect::PutIntoCombatAttacking(Objects::named("created")) ])) }).with_text("Whenever you attack, you may create a tapped and attacking token that's a copy of target attacking legendary creature you control other than Shaun, except it's not legendary and it's a Synth artifact creature in addition to its other types.")).with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::exile(Objects::Matching(ObjectFilter::permanent().subtype("Synth").token(true).you_control()))).with_text("When Shaun leaves the battlefield, exile all Synth tokens you control."))
}
