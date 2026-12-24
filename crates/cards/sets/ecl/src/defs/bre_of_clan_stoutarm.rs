use crate::helpers::*;
use crate::ids::BRE_OF_CLAN_STOUTARM;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Bre of Clan Stoutarm: {1}{W}, {T}: Another target creature you control gains flying and lifelink until end of turn.
// At the beginning of your end step, if you gained life this turn, exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost if the spell's mana value is less than or equal to the amount of life you gained this turn. Otherwise, put it into your hand.
pub fn card() -> CardDefinition {
    // The nonland card exiled this way (while it's still in exile).
    let that_card = || {
        ObjectFilter::card_in_exile()
            .among(Objects::named("exiled"))
            .not_type(Land)
    };
    CardDefinition::creature(
        BRE_OF_CLAN_STOUTARM,
        "Bre of Clan Stoutarm",
        "{2}{R}{W}",
        &["Giant", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            ]),
        )
        .with_text("{1}{W}, {T}: Another target creature you control gains flying and lifelink until end of turn."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            gained_life_this_turn(),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(
                        ObjectFilter::in_zone(FilterZone::Any).not_type(Land),
                    ),
                    with_source: false,
                }.named("exiled"),
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    // "The spell's mana value" (601.3, 716.3), not the card's.
                    spell_max_mana_value: Some(Amount::life_gained_this_turn()),
                    spells: None,
                    what: Objects::Matching(that_card()),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
                // Cast, it's on the stack now (a new object, rule 400.7).
                Effect::ReturnToHand(Objects::Matching(that_card())),
            ]),
        )
        .with_text("At the beginning of your end step, if you gained life this turn, exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost if the spell's mana value is less than or equal to the amount of life you gained this turn. Otherwise, put it into your hand."),
    )
}
