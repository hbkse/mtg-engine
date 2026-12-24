use crate::helpers::*;
use crate::ids::JELEVA_NEPHALIAS_SCOURGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Jeleva, Nephalia's Scourge: Flying
// When Jeleva enters, each player exiles the top X cards of their library, where X is the amount of mana spent to cast Jeleva.
// Whenever Jeleva attacks, you may cast an instant or sorcery spell from among cards exiled with Jeleva without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JELEVA_NEPHALIAS_SCOURGE,
        "Jeleva, Nephalia's Scourge",
        "{1}{U}{B}{R}",
        &["Vampire", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::ExileWithSource(Objects::TopOfLibrary {
            of: PlayerRef::EachPlayer,
            count: Box::new(mana_spent_on(Objects::This)),
        }))
        .with_text("When Jeleva enters, each player exiles the top X cards of their library, where X is the amount of mana spent to cast Jeleva."),
    )
    .with_ability(
        Ability::when_attacks(
            // Rules 608.2g, 607.2a; 601.2b-c / 716.3: judged as the spell
            // proposed (an Adventure, a split card's half), not the card.
            Effect::cast_any_number(
                Objects::Matching(ObjectFilter::card_in_exile().exiled_with_source()),
                true,
            )
            .cast_up_to(1)
            .casting_spells(instant_or_sorcery_spell()),
        )
        .with_text("Whenever Jeleva attacks, you may cast an instant or sorcery spell from among cards exiled with Jeleva without paying its mana cost."),
    )
}
