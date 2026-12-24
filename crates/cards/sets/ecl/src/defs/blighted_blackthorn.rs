use crate::helpers::*;
use crate::ids::BLIGHTED_BLACKTHORN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Blighted Blackthorn: Whenever this creature enters or attacks, you may blight 2. If you do, you draw a card and lose 1 life. (To blight 2, put two -1/-1 counters on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTED_BLACKTHORN,
        "Blighted Blackthorn",
        "{4}{B}",
        &["Treefolk", "Warlock"],
        3,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::may_blight(
                2,
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            ),
        )
        .with_text("Whenever this creature enters or attacks, you may blight 2. If you do, you draw a card and lose 1 life."),
    )
}
