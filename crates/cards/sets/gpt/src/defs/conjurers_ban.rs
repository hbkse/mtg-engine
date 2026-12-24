use crate::ids::CONJURERS_BAN;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Conjurer's Ban: Choose a card name. Until your next turn, spells with the chosen name can't be cast and lands with the chosen name can't be played.
// Draw a card.
pub fn card() -> CardDefinition {
    // Rules 608.2h / 611.2c: the name is fixed as the effect begins.
    // Ruling: it affects only cards (a copy of a card isn't one, 108.2).
    let banned = |zone| {
        ObjectFilter::in_zone(zone)
            .chosen_name()
            .represented_by_card()
    };
    let each = |ability| {
        Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
            PlayerRef::EachPlayer,
            ability,
        )))
    };
    CardDefinition::sorcery(CONJURERS_BAN, "Conjurer's Ban", "{W}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::CardName),
            each(StaticAbility::CantCast {
                spells: banned(FilterZone::Stack),
                casters: Who::You,
            }),
            each(StaticAbility::cant_play_lands_matching(
                Who::You,
                banned(FilterZone::Any),
            )),
            Effect::draw(1),
        ]),
    )
}
