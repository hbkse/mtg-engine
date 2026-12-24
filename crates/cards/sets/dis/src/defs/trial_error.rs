use crate::ids::TRIAL_ERROR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Trial // Error
// Trial ({W}{U}, Instant): Return all creatures blocking or blocked by target creature to their owner's hand.
// Error ({U}{B}, Instant): Counter target multicolored spell.
pub fn card() -> CardDefinition {
    let id = TRIAL_ERROR;
    let the_target = || ObjectFilter::creature().with(Predicate::IsTarget(0));
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Trial", "{W}{U}").spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Battlefield).any_of(vec![
                    ObjectFilter::creature().blocking(the_target()),
                    ObjectFilter::creature().being_blocked_by(the_target()),
                ]),
            )),
        ),
        CardDefinition::instant(id, "Error", "{U}{B}").spell(
            vec![TargetSpec::object(ObjectFilter::spell().multicolored())],
            Effect::counter(0),
        ),
    )
}
