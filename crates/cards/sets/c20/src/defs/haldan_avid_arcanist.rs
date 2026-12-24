use crate::helpers::*;
use crate::ids::HALDAN_AVID_ARCANIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Haldan, Avid Arcanist: Partner with Pako, Arcane Retriever (When this creature enters, target player may put Pako into their hand from their library, then shuffle.)
// You may play lands and cast noncreature spells from among cards you exiled that have fetch counters on them, and you may spend mana as though it were mana of any color to cast those spells.
pub fn card() -> CardDefinition {
    // "Cards you exiled": whoever owns them, exiled by an ability you
    // controlled (rule 109.5).
    let fetched = || {
        ObjectFilter::card_in_exile()
            .for_any_player()
            .with_counter(named("fetch"))
            .exiled_by_your_ability()
    };
    CardDefinition::creature(
        HALDAN_AVID_ARCANIST,
        "Haldan, Avid Arcanist",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .legendary()
    .partner_with("Pako, Arcane Retriever")
    .with_ability(Ability::Static(StaticAbility::may_play(
        fetched().with_type(CardType::Land),
    )))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        filter: fetched().not_type(CardType::Creature),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
        exiled_instead_of_graveyard: false,
    }))
    // Rule 609.4b: any color, so not for {C} costs.
    .with_ability(Ability::Static(StaticAbility::AnyColorForSpells {
        spells: fetched().not_type(CardType::Creature),
    }))
}
