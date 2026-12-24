use crate::helpers::*;
use crate::ids::TOMB_OF_URAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Tomb of Urami: {T}: Add {B}. Tomb of Urami deals 1 damage to you if you don't control an Ogre.
// {2}{B}{B}, {T}, Sacrifice all lands you control: Create Urami, a legendary 5/5 black Demon Spirit creature token with flying.
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::land(TOMB_OF_URAMI, "Tomb of Urami")
.legendary()
.with_ability(mana_ability(vec![Cost::Tap], Effect::seq(vec![
    Effect::add_mana(ManaType::Black),
    Effect::when(Condition::Not(Box::new(one_exists(ObjectFilter::permanent().subtype("Ogre").you_control()))),
        Effect::damage(1, DamageTo::Players(PlayerRef::Controller))),
])).with_text("{T}: Add {B}. Tomb of Urami deals 1 damage to you if you don't control an Ogre."))
.with_ability(Ability::activated(vec![mana("{2}{B}{B}"), Cost::Tap, Cost::SacrificeAll(lands())], vec![], Effect::create_tokens(CardDefinition::creature_token("Urami", &[Color::Black], &["Demon", "Spirit"], 5, 5).legendary().with_keywords(&[Keyword::Flying]), 1)).with_text("{2}{B}{B}, {T}, Sacrifice all lands you control: Create Urami, a legendary 5/5 black Demon Spirit creature token with flying."))
}
