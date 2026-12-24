use crate::helpers::*;
use crate::ids::TOLABOW_LOCH_RASCAL;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tolabow, Loch Rascal: Rulebreaker — If Tolabow, Loch Rascal is your commander, the color identity of instant and sorcery cards in your deck can include one color of your choice not in your commander's color identity, and your deck can have any basic land cards.
// Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Otter creature token with prowess. (Whenever you cast a noncreature spell, it gets +1/+1 until end of turn.)
// No game here has a commander (rule 903.3), so Rulebreaker does nothing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOLABOW_LOCH_RASCAL, "Tolabow, Loch Rascal", "{2}{U}{U}", &["Otter"], 3, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::create_tokens(token("blb", token_ids::OTTER), 1),
            )
            .with_text("Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Otter creature token with prowess."),
        )
}
