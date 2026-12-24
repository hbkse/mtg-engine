use crate::helpers::*;
use crate::ids::DARK_SALVATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dark Salvation: Target player creates X 2/2 black Zombie creature tokens, then up to one target creature gets -1/-1 until end of turn for each Zombie that player controls.
pub fn card() -> CardDefinition {
    let zombies = Amount::Scaled(
        Box::new(count(
            ObjectFilter::permanent()
                .subtype("Zombie")
                .controlled_by_target(0),
        )),
        -1,
    );
    CardDefinition::sorcery(DARK_SALVATION, "Dark Salvation", "{X}{X}{B}").spell(
        vec![TargetSpec::player(), TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Target(0),
                token("emn", token_ids::ZOMBIE_2_2_BLACK),
                Amount::X,
            ),
            Effect::Pump {
                what: Objects::Target(1),
                power: zombies.clone(),
                toughness: zombies,
            },
        ]),
    )
}
