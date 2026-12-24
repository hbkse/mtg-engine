use crate::helpers::*;
use crate::ids::NAKIA_WAKANDAN_OPERATIVE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Nakia, Wakandan Operative: Reach
// Whenever your commander enters, you become the monarch.
// {2}, {T}: Put two +1/+1 counters on target creature or Vehicle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NAKIA_WAKANDAN_OPERATIVE, "Nakia, Wakandan Operative", "{2}{G}", &["Human", "Warrior", "Hero"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            // Rule 903.3: "your commander" is a commander you own, whoever
            // controls it; outside a Commander game there is none.
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().commander().owned_by(ControllerFilter::You)),
                vec![],
                Effect::become_monarch(PlayerRef::Controller),
            )
            .with_text("Whenever your commander enters, you become the monarch."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                ..ActivatedAbility::new(
                    vec![mana("{2}"), Cost::Tap],
                    vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::creature(),
                        ObjectFilter::permanent().subtype("Vehicle"),
                    ]))],
                    plus_one(Objects::Target(0), 2),
                )
            })
            .with_text("{2}, {T}: Put two +1/+1 counters on target creature or Vehicle. Activate only as a sorcery."),
        )
}
