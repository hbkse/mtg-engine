use crate::ids::CASE_FILE_AUDITOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Case File Auditor: When this creature enters and whenever you solve a Case, look at the top six cards of your library. You may reveal an enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// You may spend mana as though it were mana of any color to cast Case spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CASE_FILE_AUDITOR,
        "Case File Auditor",
        "{2}{W}",
        &["Human", "Detective"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::solves_case(Who::You)]),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library().with_type(CardType::Enchantment),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("When this creature enters and whenever you solve a Case, look at the top six cards of your library. You may reveal an enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    // Rule 609.4b: only to cast Case spells.
    .with_ability(Ability::Static(
        StaticAbility::spend_mana_as_though(None, None)
            .for_spells(ObjectFilter::in_zone(FilterZone::Any).subtype("Case")),
    ))
}
