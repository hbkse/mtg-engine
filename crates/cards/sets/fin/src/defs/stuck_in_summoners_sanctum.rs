use crate::ids::STUCK_IN_SUMMONERS_SANCTUM;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stuck in Summoner's Sanctum: Flash
// Enchant artifact or creature
// When this Aura enters, tap enchanted permanent.
// Enchanted permanent doesn't untap during its controller's untap step and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STUCK_IN_SUMMONERS_SANCTUM,
        "Stuck in Summoner's Sanctum",
        "{2}{U}",
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .with_type(CardType::Creature),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Tap(Objects::Attached),
        )
        .with_text("When this Aura enters, tap enchanted permanent."),
    )
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    // Mana abilities included (rule 602.5).
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
}
