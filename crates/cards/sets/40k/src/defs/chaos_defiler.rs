use crate::helpers::*;
use crate::ids::CHAOS_DEFILER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Chaos Defiler: Trample
// Battle Cannon — When this creature enters or dies, for each opponent, choose a nonland permanent that player controls. Destroy one of them chosen at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAOS_DEFILER, "Chaos Defiler", "{3}{B}{R}", &["Demon", "Construct"], 5, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
                vec![],
                // Two players: one permanent is chosen, for the one
                // opponent, so it's the one chosen at random.
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, nonland_permanent().opponent_controls(), 1).named("chosen"),
                    Effect::Destroy(Objects::named("chosen")),
                ]),
            )
            .with_text("Battle Cannon — When this creature enters or dies, for each opponent, choose a nonland permanent that player controls. Destroy one of them chosen at random."),
        )
}
