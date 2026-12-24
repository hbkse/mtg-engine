use crate::helpers::*;
use crate::ids::HAKODA_SELFLESS_COMMANDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hakoda, Selfless Commander: Vigilance
// You may look at the top card of your library any time.
// You may cast Ally spells from the top of your library.
// Sacrifice Hakoda: Creatures you control get +0/+5 and gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAKODA_SELFLESS_COMMANDER,
        "Hakoda, Selfless Commander",
        "{3}{W}",
        &["Human", "Warrior", "Ally"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
exiled_instead_of_graveyard: false,
life_for_mana_value: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .subtype("Ally")
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                pump_team(0, 5),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Indestructible,
                ),
            ]),
        )
        .with_text("Sacrifice Hakoda: Creatures you control get +0/+5 and gain indestructible until end of turn."),
    )
}
