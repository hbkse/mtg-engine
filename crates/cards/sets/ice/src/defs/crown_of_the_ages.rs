use crate::helpers::*;
use crate::ids::CROWN_OF_THE_AGES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crown of the Ages: {4}, {T}: Attach target Aura attached to a creature to another creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CROWN_OF_THE_AGES, "Crown of the Ages", "{2}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(ObjectFilter::creature()),
            )],
            Effect::seq(vec![
                // Rules 701.3a-b: "another creature" isn't targeted; it's
                // chosen as the ability resolves.
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::creature().attachable_by(0),
                    1,
                )
                .named("chosen"),
                Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::named("chosen"),
                },
            ]),
        )
        .with_text("{4}, {T}: Attach target Aura attached to a creature to another creature."),
    )
}
