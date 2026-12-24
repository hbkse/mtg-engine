use crate::ids::NECRON_DEATHMARK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Necron Deathmark: Flash
// Synaptic Disintegrator — When this creature enters, destroy up to one target creature and target player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECRON_DEATHMARK,
        "Necron Deathmark",
        "{3}{B}{B}",
        &["Necron"],
        5,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional(), TargetSpec::player()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::Mill {
                    player: PlayerRef::Target(1),
                    count: Amount::Fixed(3),
                },
            ]),
        )
        .with_text("Synaptic Disintegrator — When this creature enters, destroy up to one target creature and target player mills three cards."),
    )
}
