use crate::helpers::*;
use crate::ids::PAUL_ATREIDES_DUCAL_HEIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Paul Atreides, Ducal Heir: Vigilance
// Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// {T}: Put a +1/+1 counter on each other creature you control. Activate only if Paul Atreides's power is 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PAUL_ATREIDES_DUCAL_HEIR, "Paul Atreides, Ducal Heir", "{1}{W}", &["Human", "Noble"], 1, 2)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::training())
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().min_power(4),
                }),
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![],
                    plus_counter(Objects::Matching(creatures_you_control().other())),
                )
            })
            .with_text("{T}: Put a +1/+1 counter on each other creature you control. Activate only if Paul Atreides's power is 4 or greater."),
        )
}
