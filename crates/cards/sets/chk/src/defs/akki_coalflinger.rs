use crate::helpers::*;
use crate::ids::AKKI_COALFLINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Akki Coalflinger: First strike
// {R}, {T}: Attacking creatures gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKKI_COALFLINGER,
        "Akki Coalflinger",
        "{1}{R}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature().attacking()),
                Keyword::FirstStrike,
            ),
        )
        .with_text("{R}, {T}: Attacking creatures gain first strike until end of turn."),
    )
}
