use crate::ids::SILENT_BLADE_ONI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Silent-Blade Oni: Ninjutsu {4}{U}{B} ({4}{U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, look at that player's hand. You may cast a spell from among those cards without paying its mana cost.
pub fn card() -> CardDefinition {
    let theirs = ControllerFilter::TriggeringPlayer;
    CardDefinition::creature(
        SILENT_BLADE_ONI,
        "Silent-Blade Oni",
        "{3}{U}{U}{B}{B}",
        &["Demon", "Ninja"],
        6,
        5,
    )
    .with_ability(Ability::ninjutsu("{4}{U}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::look_at_hand(theirs),
                Effect::CastAnyNumber {
                    what: Objects::Matching(ObjectFilter::card_in_hand().controlled_by(theirs)),
                    free: true,
                    max: Some(1),
                    play_lands: false,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, look at that player's hand. You may cast a spell from among those cards without paying its mana cost."),
    )
}
