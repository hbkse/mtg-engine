use crate::ids::IMPERIAL_EDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Imperial Edict: Target opponent chooses a creature they control. Destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPERIAL_EDICT, "Imperial Edict", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Target(0),
                ObjectFilter::creature().controlled_by_target(0),
                1,
            )
            .named("chosen"),
            Effect::Destroy(Objects::named("chosen")),
        ]),
    )
}
