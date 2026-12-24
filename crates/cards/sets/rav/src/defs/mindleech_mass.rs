use crate::ids::MINDLEECH_MASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mindleech Mass: Trample
// Whenever this creature deals combat damage to a player, you may look at that player's hand. If you do, you may cast a spell from among those cards without paying its mana cost.
pub fn card() -> CardDefinition {
    let theirs = ControllerFilter::TriggeringPlayer;
    CardDefinition::creature(MINDLEECH_MASS, "Mindleech Mass", "{5}{U}{B}{B}", &["Horror"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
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
                    ])),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, you may look at that player's hand. If you do, you may cast a spell from among those cards without paying its mana cost."),
        )
}
