use crate::helpers::*;
use crate::ids::DAMOCLES_BASE_SWORD_OF_KANG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Damocles Base, Sword of Kang: Flying, deathtouch
// Whenever Damocles Base deals combat damage to a player, that player faces a villainous choice — They sacrifice a nontoken creature of their choice, or they lose 2 life and you draw two cards.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DAMOCLES_BASE_SWORD_OF_KANG, "Damocles Base, Sword of Kang", "{4}{B}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::faces_villainous_choice(
                    PlayerRef::Triggering,
                    [
                        (
                            "They sacrifice a nontoken creature of their choice",
                            Effect::PlayerSacrifices {
                                player: PlayerRef::ThatPlayer,
                                filter: ObjectFilter::creature().token(false),
                                count: Amount::Fixed(1),
                            },
                        ),
                        (
                            "They lose 2 life and you draw two cards",
                            Effect::seq(vec![
                                Effect::LoseLife {
                                    player: PlayerRef::ThatPlayer,
                                    amount: Amount::Fixed(2),
                                },
                                Effect::draw(2),
                            ]),
                        ),
                    ],
                ),
            )
            .with_text("Whenever Damocles Base deals combat damage to a player, that player faces a villainous choice — They sacrifice a nontoken creature of their choice, or they lose 2 life and you draw two cards."),
        )
        .with_ability(Ability::crew(3))
}
