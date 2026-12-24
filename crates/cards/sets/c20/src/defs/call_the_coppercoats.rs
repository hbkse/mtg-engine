use crate::helpers::*;
use crate::ids::CALL_THE_COPPERCOATS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Call the Coppercoats: Strive — This spell costs {1}{W} more to cast for each target beyond the first.
// Choose any number of target opponents. Create X 1/1 white Human Soldier creature tokens, where X is the number of creatures those opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CALL_THE_COPPERCOATS, "Call the Coppercoats", "{2}{W}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{1}{W}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::opponent().any_number()],
            // One opponent at most in a two-player game (rule 115.3: a
            // player can't be chosen twice for one word "target").
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("iko", token_ids::HUMAN_SOLDIER_1_1_WHITE),
                count(ObjectFilter::creature().controlled_by_target(0)),
            ),
        )
}
