use crate::ids::MAELSTROM_ARTISAN_ROCKET_VOLLEY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Maelstrom Artisan: Haste
// This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Rocket Volley: Destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAELSTROM_ARTISAN_ROCKET_VOLLEY,
        "Maelstrom Artisan",
        "{1}{R}{R}",
        &["Minotaur", "Sorcerer"],
        3,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(MAELSTROM_ARTISAN_ROCKET_VOLLEY, "Rocket Volley", "{1}{R}").spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
