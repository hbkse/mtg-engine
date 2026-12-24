use crate::helpers::*;
use crate::ids::DRAUGR_NECROMANCER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Draugr Necromancer: If a nontoken creature an opponent controls would die, exile that card with an ice counter on it instead.
// You may cast spells from among cards in exile your opponents own with ice counters on them, and you may spend mana from snow sources as though it were mana of any color to cast those spells.
pub fn card() -> CardDefinition {
    let iced = || {
        ObjectFilter::card_in_exile()
            .owned_by(ControllerFilter::Opponent)
            .with_counter(named("ice"))
    };
    CardDefinition::creature(
        DRAUGR_NECROMANCER,
        "Draugr Necromancer",
        "{3}{B}",
        &["Zombie", "Cleric"],
        4,
        4,
    )
    .with_supertype(Supertype::Snow)
    // Rules 614.1a / 122.6.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().token(false).opponent_controls(),
        },
        instead: Instead::ExileWithCounters(vec![(named("ice"), 1)]),
    }))
    // Rules 601.3 / 609.4b / 107.4h.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        filter: iced(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
        exiled_instead_of_graveyard: false,
    }))
    .with_ability(Ability::Static(
        StaticAbility::spend_mana_as_though(None, None)
            .for_spells(iced())
            .from_snow_sources(),
    ))
}
