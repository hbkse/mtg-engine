use crate::ids::WYLIE_DUKE_ATIIN_HERO;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Wylie Duke, Atiin Hero: Vigilance
// Whenever Wylie Duke becomes tapped, you gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WYLIE_DUKE_ATIIN_HERO,
        "Wylie Duke, Atiin Hero",
        "{1}{G}{W}",
        &["Human", "Ranger"],
        4,
        2,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text("Whenever Wylie Duke becomes tapped, you gain 1 life and draw a card."),
    )
}
