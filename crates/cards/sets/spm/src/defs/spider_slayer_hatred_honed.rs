use crate::helpers::*;
use crate::ids::SPIDER_SLAYER_HATRED_HONED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Spider-Slayer, Hatred Honed: Whenever Spider-Slayer deals damage to a Spider, destroy that creature.
// {6}, Exile this card from your graveyard: Create two tapped 1/1 colorless Robot artifact creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_SLAYER_HATRED_HONED,
        "Spider-Slayer, Hatred Honed",
        "{2}",
        &["Human", "Villain"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached_self())
                    .object(ObjectFilter::creature().subtype("Spider")),
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever Spider-Slayer deals damage to a Spider, destroy that creature."),
    )
    .with_ability(graveyard_ability(
        vec![mana("{6}"), Cost::ExileThis],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token(
                "spm",
                token_ids::ROBOT_1_1_COLORLESS_ARTIFACT_FLYING,
            )),
            count: Amount::Fixed(2),
            tapped: true,
            counters: vec![],
            attached_to: None,
        },
        None,
        "{6}, Exile this card from your graveyard: Create two tapped 1/1 colorless Robot artifact creature tokens with flying.",
    ))
}
