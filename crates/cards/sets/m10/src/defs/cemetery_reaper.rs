use crate::helpers::*;
use crate::ids::CEMETERY_REAPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cemetery Reaper: Other Zombie creatures you control get +1/+1.
// {2}{B}, {T}: Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEMETERY_REAPER,
        "Cemetery Reaper",
        "{1}{B}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Zombie").other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(Creature),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::create_tokens(token("m10", token_ids::ZOMBIE_2_2_BLACK), 1),
            ]),
        )
        .with_text("{2}{B}, {T}: Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token."),
    )
}
