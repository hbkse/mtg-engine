use crate::helpers::*;
use crate::ids::AYESHA_TANAKA;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Ayesha Tanaka: Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// {T}: Counter target activated ability from an artifact source unless that ability's controller pays {W}. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AYESHA_TANAKA, "Ayesha Tanaka", "{W}{W}{U}{U}", &["Human", "Artificer"], 2, 2).legendary().with_keywords(&[Keyword::Banding]).with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::with_filter(TargetFilter::stack_ability(ControllerFilter::Any).activated_only().from_source(ObjectFilter::permanent().with_type(CardType::Artifact)))], Effect::PayOrElse { payer: PlayerRef::ControllerOfTarget(0), cost: ResolutionCost::Mana { mana: cost("{W}"), life: 0 }, then: None, otherwise: Some(Box::new(Effect::counter(0))) }).with_text("{T}: Counter target activated ability from an artifact source unless that ability's controller pays {W}."))
}
