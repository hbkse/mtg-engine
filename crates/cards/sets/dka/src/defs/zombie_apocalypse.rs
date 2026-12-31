use crate::ids::ZOMBIE_APOCALYPSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zombie Apocalypse: Return all Zombie creature cards from your graveyard to the battlefield tapped, then destroy all Humans.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ZOMBIE_APOCALYPSE, "Zombie Apocalypse", "{3}{B}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature)
                        .subtype("Zombie"),
                ),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().subtype("Human"),
            )),
        ]),
    )
}
