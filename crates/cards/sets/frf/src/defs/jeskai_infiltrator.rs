use crate::helpers::*;
use crate::ids::JESKAI_INFILTRATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jeskai Infiltrator: This creature can't be blocked as long as you control no other creatures.
// When this creature deals combat damage to a player, exile it and the top card of your library in a face-down pile, shuffle that pile, then manifest those cards. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    let pile = || {
        Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::card_in_exile().among(Objects::named("exiled")),
            ObjectFilter::card_in_exile().among(Objects::named("exiled next")),
        ]))
    };
    CardDefinition::creature(JESKAI_INFILTRATOR, "Jeskai Infiltrator", "{2}{U}", &["Human", "Monk"], 2, 3)
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(you_control_one(creatures_you_control().other()))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Rule 406.3: a face-down pile of it and the top card.
                Effect::ExileFaceDown(Objects::This).named("exiled"),
                Effect::ExileFaceDown(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(1)) }).named("exiled next"),
                Effect::ShufflePile(pile()).named("put away"),
                Effect::manifest(Objects::named("put away")),
            ]),
        )
        .with_text("When this creature deals combat damage to a player, exile it and the top card of your library in a face-down pile, shuffle that pile, then manifest those cards."),
    )
}
