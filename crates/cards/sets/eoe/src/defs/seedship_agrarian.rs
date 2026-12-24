use crate::helpers::*;
use crate::ids::SEEDSHIP_AGRARIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Seedship Agrarian: Whenever this creature becomes tapped, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEDSHIP_AGRARIAN,
        "Seedship Agrarian",
        "{3}{G}",
        &["Insect", "Scientist"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
        )
        .with_text("Whenever this creature becomes tapped, create a Lander token."),
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], plus_one_counter(Objects::This)).with_text(
            "Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
