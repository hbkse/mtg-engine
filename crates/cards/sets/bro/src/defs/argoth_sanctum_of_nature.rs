use crate::helpers::*;
use crate::ids::{ARGOTH_SANCTUM_OF_NATURE, TITANIA_GAEA_INCARNATE, TITANIA_VOICE_OF_GAEA};
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Argoth, Sanctum of Nature: This land enters tapped unless you control a legendary green creature.
// {T}: Add {G}.
// {2}{G}{G}, {T}: Create a 2/2 green Bear creature token, then mill three cards. Activate only as a sorcery.
// (Melds with Titania, Voice of Gaea.)
// The meld reminder text is not rules text; the meld pair is card data
// (rule 713.1): Titania's ability melds them.
pub fn card() -> CardDefinition {
    CardDefinition::land(ARGOTH_SANCTUM_OF_NATURE, "Argoth, Sanctum of Nature")
        .melds_with(TITANIA_VOICE_OF_GAEA, TITANIA_GAEA_INCARNATE)
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::creature()
                .supertype(Supertype::Legendary)
                .color(Color::Green)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{G}{G}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("bro", token_ids::BEAR_2_2_GREEN), 1),
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    },
                ]),
            )
            .with_text("{2}{G}{G}, {T}: Create a 2/2 green Bear creature token, then mill three cards. Activate only as a sorcery."),
        )
}
