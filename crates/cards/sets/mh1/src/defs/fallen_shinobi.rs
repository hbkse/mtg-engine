use crate::ids::FALLEN_SHINOBI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Fallen Shinobi: Ninjutsu {2}{U}{B} ({2}{U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, that player exiles the top two cards of their library. Until end of turn, you may play those cards without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FALLEN_SHINOBI, "Fallen Shinobi", "{3}{U}{B}", &["Zombie", "Ninja"], 5, 4)
    .with_ability(Ability::ninjutsu("{2}{U}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(2)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player exiles the top two cards of their library. Until end of turn, you may play those cards without paying their mana costs."),
    )
}
