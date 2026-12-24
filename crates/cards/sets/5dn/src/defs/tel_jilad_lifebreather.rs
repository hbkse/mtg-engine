use crate::helpers::*;
use crate::ids::TEL_JILAD_LIFEBREATHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Tel-Jilad Lifebreather: {G}, {T}, Sacrifice a Forest: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEL_JILAD_LIFEBREATHER,
        "Tel-Jilad Lifebreather",
        "{4}{G}",
        &["Troll", "Shaman"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{G}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Forest").you_control()),
            ],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{G}, {T}, Sacrifice a Forest: Regenerate target creature."),
    )
}
