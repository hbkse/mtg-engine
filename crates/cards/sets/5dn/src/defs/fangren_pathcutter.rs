use crate::ids::FANGREN_PATHCUTTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Fangren Pathcutter: Whenever this creature attacks, attacking creatures gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANGREN_PATHCUTTER,
        "Fangren Pathcutter",
        "{4}{G}{G}",
        &["Beast"],
        4,
        6,
    )
    .with_ability(
        Ability::when_attacks(Effect::gain_keyword(
            Objects::Matching(ObjectFilter::creature().attacking()),
            Keyword::Trample,
        ))
        .with_text(
            "Whenever this creature attacks, attacking creatures gain trample until end of turn.",
        ),
    )
}
