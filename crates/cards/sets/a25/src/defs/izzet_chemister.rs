use crate::helpers::*;
use crate::ids::IZZET_CHEMISTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Izzet Chemister: Haste
// {R}, {T}: Exile target instant or sorcery card from your graveyard.
// {1}{R}, {T}, Sacrifice this creature: Cast any number of cards exiled with this creature without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IZZET_CHEMISTER,
        "Izzet Chemister",
        "{2}{R}",
        &["Goblin", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("{R}, {T}: Exile target instant or sorcery card from your graveyard."),
    )
    // Rule 608.2g: cast as the ability resolves.
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::cast_any_number(
                Objects::Matching(ObjectFilter::card_in_exile().exiled_with_source()),
                true,
            ),
        )
        .with_text("{1}{R}, {T}, Sacrifice this creature: Cast any number of cards exiled with this creature without paying their mana costs."),
    )
}
