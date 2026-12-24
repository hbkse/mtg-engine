use crate::helpers::*;
use crate::ids::TWITCHING_DOLL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};

// Twitching Doll: {T}: Add one mana of any color. Put a nest counter on this creature.
// {T}, Sacrifice this creature: Create a 2/2 green Spider creature token with reach for each counter on this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWITCHING_DOLL,
        "Twitching Doll",
        "{1}{G}",
        &["Spider", "Toy"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
            put_counters(Objects::This, named("nest"), 1),
        ]),
    ))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::CreateTokens {
                    player: mtg_engine_core::effect::PlayerRef::Controller,
                    token: Box::new(token("dsk", token_ids::SPIDER_2_2_GREEN)),
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TotalCounters,
                    },
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
        })
        .with_text("{T}, Sacrifice this creature: Create a 2/2 green Spider creature token with reach for each counter on this creature. Activate only as a sorcery."),
    )
}
