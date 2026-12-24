use crate::helpers::*;
use crate::ids::WRECK_HUNTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wreck Hunter: Flash
// When this creature enters, choose target player. You create a tapped Powerstone token for each nonland card in that player's graveyard that was put there from the battlefield this turn. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(WRECK_HUNTER, "Wreck Hunter", "{B}{B}", &["Human", "Artificer"], 2, 2)
.with_keywords(&[Keyword::Flash])
.with_ability(Ability::triggered(
    Trigger::this_enters(),
    vec![TargetSpec::player()],
    Effect::create_tokens_for(
        PlayerRef::Controller,
        token("brc", token_ids::POWERSTONE),
        count(ObjectFilter::card_in_graveyard()
            .not_type(CardType::Land)
            .controlled_by_target(0)
            .put_into_graveyard_from_battlefield_this_turn()),
    ).tapped(),
).with_text("When this creature enters, choose target player. You create a tapped Powerstone token for each nonland card in that player's graveyard that was put there from the battlefield this turn. (It's an artifact with \"{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.\")"))
}
