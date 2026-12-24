use crate::helpers::*;
use crate::ids::HAND_OF_THE_PRAETORS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hand of the Praetors: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// Other creatures you control with infect get +1/+1.
// Whenever you cast a creature spell with infect, target player gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAND_OF_THE_PRAETORS,
        "Hand of the Praetors",
        "{3}{B}",
        &["Phyrexian", "Zombie"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(Ability::anthem(
        creatures_you_control()
            .other()
            .with_keyword(Keyword::Infect),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .with_keyword(Keyword::Infect),
            ),
            vec![TargetSpec::player()],
            Effect::poison_counters(PlayerRef::Target(0), 1),
        )
        .with_text(
            "Whenever you cast a creature spell with infect, target player gets a poison counter.",
        ),
    )
}
