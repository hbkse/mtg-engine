use crate::ids::PURGING_STORMBROOD_ABSORB_ESSENCE;
use mtg_engine_core::ability::Keyword::{Flying, Hexproof, Lifelink};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Purging Stormbrood: Flying
// Ward—Pay 2 life.
// When this creature enters, remove all counters from up to one target creature.
// // Absorb Essence: Target creature gets +2/+2 and gains lifelink and hexproof until end of turn. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURGING_STORMBROOD_ABSORB_ESSENCE,
        "Purging Stormbrood",
        "{4}{B}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("", 2))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::RemoveAllCounters(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, remove all counters from up to one target creature.",
        ),
    )
    .with_omen(
        CardDefinition::instant(
            PURGING_STORMBROOD_ABSORB_ESSENCE,
            "Absorb Essence",
            "{1}{W}",
        )
        .with_subtypes(&["Omen"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::gain_keyword(Objects::Target(0), Lifelink),
                Effect::gain_keyword(Objects::Target(0), Hexproof),
            ]),
        ),
    )
}
