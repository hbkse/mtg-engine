use crate::helpers::*;
use crate::ids::SPIRIT_MASCOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spirit Mascot: Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRIT_MASCOT, "Spirit Mascot", "{R}{W}", &["Spirit", "Ox"], 2, 2)
        .with_ability(
            Ability::triggered(cards_leave_your_graveyard(), vec![], Effect::plus_one_counters_on_self(1))
                .with_text("Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature."),
        )
}
