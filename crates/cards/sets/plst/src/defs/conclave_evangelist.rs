use crate::helpers::*;
use crate::ids::CONCLAVE_EVANGELIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Conclave Evangelist: Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// Whenever this creature deals combat damage to a player, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCLAVE_EVANGELIST,
        "Conclave Evangelist",
        "{3}{G/W}{G/W}",
        &["Elephant", "Cleric"],
        4,
        4,
    )
    .with_ability(Ability::myriad())
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            token_copy(Objects::This, CopyExceptions::default()),
        )
        .with_text("Whenever this creature deals combat damage to a player, create a token that's a copy of this creature."),
    )
}
