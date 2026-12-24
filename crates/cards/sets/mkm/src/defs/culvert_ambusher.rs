use crate::ids::CULVERT_AMBUSHER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Culvert Ambusher: When this creature enters or is turned face up, target creature blocks this turn if able.
// Disguise {4}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CULVERT_AMBUSHER,
        "Culvert Ambusher",
        "{3}{G}{G}",
        &["Wurm", "Horror"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::turned_face_up()]),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
        )
        .with_text("When this creature enters or is turned face up, target creature blocks this turn if able."),
    )
    .with_ability(Ability::disguise("{4}{G}"))
}
