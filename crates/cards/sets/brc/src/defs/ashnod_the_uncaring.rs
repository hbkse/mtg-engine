use crate::helpers::*;
use crate::ids::ASHNOD_THE_UNCARING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Ashnod the Uncaring: Deathtouch
// Whenever you activate an ability of an artifact or creature that isn't a mana ability, if one or more permanents were sacrificed to activate it, you may copy that ability. You may choose new targets for the copy. (Sacrificing an artifact for mana to activate an ability doesn't count.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASHNOD_THE_UNCARING, "Ashnod the Uncaring", "{2}{U}{B}{R}", &["Human", "Artificer"], 1, 4)
.legendary()
.with_keywords(&[Keyword::Deathtouch])
.with_ability(Ability::triggered(
    // Rule 605.1a: mana abilities record no activation event.
    Trigger::On(
        EventFilter::new(EventKind::AbilityActivated)
            .by(Who::You)
            .source(ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]))
            .with(EventPredicate::SacrificedToActivate),
    ),
    vec![],
    Effect::Optional { effect: Box::new(Effect::CopyAbility { target: Objects::TriggeringOther }) },
).with_text("Whenever you activate an ability of an artifact or creature that isn't a mana ability, if one or more permanents were sacrificed to activate it, you may copy that ability. You may choose new targets for the copy."))
}
