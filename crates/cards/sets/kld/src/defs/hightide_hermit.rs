use crate::ids::HIGHTIDE_HERMIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Defender, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hightide Hermit: Defender
// When this creature enters, you get {E}{E}{E}{E} (four energy counters).
// Pay {E}{E}: This creature can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGHTIDE_HERMIT,
        "Hightide Hermit",
        "{4}{U}",
        &["Crab"],
        4,
        4,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 4))
            .with_text("When this creature enters, you get {E}{E}{E}{E} (four energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayEnergy(2)],
            vec![],
            // Rule 702.3b.
            Effect::gain_ability(
                Objects::This,
                Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                    filter: ObjectFilter::attached_self(),
                }),
            ),
        )
        .with_text(
            "Pay {E}{E}: This creature can attack this turn as though it didn't have defender.",
        ),
    )
}
