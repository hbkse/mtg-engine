use crate::ids::JACES_MACHINATIONS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Jace's Machinations: Until end of turn, you may activate loyalty abilities of Jace planeswalkers you control on any player's turn any time you could cast an instant. Empower Jace 8. (Put eight loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(JACES_MACHINATIONS, "Jace's Machinations", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::grant_player_abilities(vec![Ability::Static(
                StaticAbility::LoyaltyAbilitiesAtInstantSpeed {
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Planeswalker)
                        .subtype("Jace")
                        .you_control(),
                },
            )]),
            Effect::empower_jace(8),
        ]),
    )
}
