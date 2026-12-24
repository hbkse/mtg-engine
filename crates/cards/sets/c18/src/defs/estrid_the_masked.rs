use crate::helpers::*;
use crate::ids::ESTRID_THE_MASKED;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Estrid, the Masked: +2: Untap each enchanted permanent you control.
// −1: Create a white Aura enchantment token named Mask attached to another target permanent. The token has enchant permanent and umbra armor.
// −7: Mill seven cards. Return all non-Aura enchantment cards from your graveyard to the battlefield, then do the same for Aura cards.
// Estrid, the Masked can be your commander.
pub fn card() -> CardDefinition {
    // Which deck it may command (rule 903.3) is no part of a game.

    let enchantments = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Enchantment)
    };
    let return_all = |what: ObjectFilter| Effect::PutOntoBattlefield {
        what: Objects::Matching(what),
        owner_controls: false,
        tapped: false,
        counters: vec![],
        under: None,
        attached_to: None,
    };
    CardDefinition::planeswalker(ESTRID_THE_MASKED, "Estrid, the Masked", "{1}{G}{W}{U}", "Estrid", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(2, vec![], Effect::Untap(Objects::Matching(
                ObjectFilter::permanent().you_control().enchanted(true),
            )))
            .with_text("+2: Untap each enchanted permanent you control."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![TargetSpec::object(ObjectFilter::permanent().other())],
                // Rule 303.4i: not created if it can't be attached there.
                Effect::create_tokens(token("c18", token_ids::MASK), 1).attached_to(Objects::Target(0)),
            )
            .with_text("−1: Create a white Aura enchantment token named Mask attached to another target permanent. The token has enchant permanent and umbra armor."),
        )
        .with_ability(
            Ability::loyalty(-7, vec![], Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(7),
                },
                return_all(enchantments().not_subtype("Aura")),
                // Rules 303.4f-g: each Aura's recipient is chosen as it enters;
                // one that can enchant nothing stays where it is.
                return_all(enchantments().subtype("Aura")),
            ]))
            .with_text("−7: Mill seven cards. Return all non-Aura enchantment cards from your graveyard to the battlefield, then do the same for Aura cards."),
        )
}
