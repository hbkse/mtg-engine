use crate::helpers::*;
use crate::ids::DRIVNOD_CARNAGE_DOMINUS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Drivnod, Carnage Dominus: If a creature dying causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
// {B/P}{B/P}, Exile three creature cards from your graveyard: Put an indestructible counter on Drivnod. ({B/P} can be paid with either {B} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRIVNOD_CARNAGE_DOMINUS,
        "Drivnod, Carnage Dominus",
        "{3}{B}{B}",
        &["Phyrexian", "Horror"],
        8,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::dies(ObjectFilter::creature()),
        ),
    ))
    .with_ability(
        Ability::activated(
            vec![
                mana("{B/P}{B/P}"),
                Cost::exile_cards(creature_card_in_your_graveyard(), 3),
            ],
            vec![],
            put_counters(Objects::This, named("indestructible"), 1),
        )
        .with_text("{B/P}{B/P}, Exile three creature cards from your graveyard: Put an indestructible counter on Drivnod."),
    )
}
