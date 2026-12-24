use crate::helpers::*;
use crate::ids::SELUMA_LIGHT_OF_AYSEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seluma, Light of Aysen: Rulebreaker — A deck with this commander can have Angel cards of any color identity and any basic land cards.
// Flying
// Whenever Seluma deals combat damage to a player, return target Angel creature card from your graveyard to the battlefield.
// No game here has a commander (rule 903.3), so Rulebreaker does nothing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELUMA_LIGHT_OF_AYSEN,
        "Seluma, Light of Aysen",
        "{4}{W}",
        &["Angel", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .subtype("Angel")
                    .you_own(),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Whenever Seluma deals combat damage to a player, return target Angel creature card from your graveyard to the battlefield."),
    )
}
