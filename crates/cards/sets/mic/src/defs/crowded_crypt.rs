use crate::helpers::*;
use crate::ids::CROWDED_CRYPT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;

// Crowded Crypt: {T}: Add {B}.
// Whenever a creature you control dies, put a corpse counter on this artifact.
// {4}{B}{B}, {T}, Sacrifice this artifact: Create a 2/2 black Zombie creature token with decayed for each corpse counter on this artifact. (A creature with decayed can't block. When it attacks, sacrifice it at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CROWDED_CRYPT, "Crowded Crypt", "{2}{B}")
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                put_counters(Objects::This, named("corpse"), 1),
            )
            .with_text("Whenever a creature you control dies, put a corpse counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}{B}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                // Rule 608.2h: its counters as it last existed.
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("mic", token_ids::ZOMBIE_2_2_BLACK_DECAYED),
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("corpse")),
                    },
                ),
            )
            .with_text("{4}{B}{B}, {T}, Sacrifice this artifact: Create a 2/2 black Zombie creature token with decayed for each corpse counter on this artifact."),
        )
}
