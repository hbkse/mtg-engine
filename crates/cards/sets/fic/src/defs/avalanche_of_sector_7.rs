use crate::helpers::*;
use crate::ids::AVALANCHE_OF_SECTOR_7;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Avalanche of Sector 7: Menace
// Avalanche of Sector 7's power is equal to the number of artifacts your opponents control.
// Whenever an opponent activates an ability of an artifact they control, Avalanche of Sector 7 deals 1 damage to that player.
pub fn card() -> CardDefinition {
    let their_artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .opponent_controls()
    };
    CardDefinition::creature(
        AVALANCHE_OF_SECTOR_7,
        "Avalanche of Sector 7",
        "{2}{R}",
        &["Human", "Rebel"],
        0,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(their_artifacts()),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(
        Ability::triggered(
            // Mana abilities too: the text doesn't leave them out.
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::Opponent)
                    .object(their_artifacts())
                    .with(EventPredicate::IncludingManaAbilities),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an opponent activates an ability of an artifact they control, Avalanche of Sector 7 deals 1 damage to that player."),
    )
}
