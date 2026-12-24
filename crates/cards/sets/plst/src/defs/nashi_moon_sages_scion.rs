use crate::ids::NASHI_MOON_SAGES_SCION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Nashi, Moon Sage's Scion: Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever Nashi deals combat damage to a player, exile the top card of each player's library. Until end of turn, you may play one of those cards. If you cast a spell this way, pay life equal to its mana value rather than paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NASHI_MOON_SAGES_SCION,
        "Nashi, Moon Sage's Scion",
        "{1}{B}{B}",
        &["Rat", "Ninja"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::ninjutsu("{3}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        up_to: Some(1),
                        life_for_mana_value: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever Nashi deals combat damage to a player, exile the top card of each player's library. Until end of turn, you may play one of those cards. If you cast a spell this way, pay life equal to its mana value rather than paying its mana cost."),
    )
}
