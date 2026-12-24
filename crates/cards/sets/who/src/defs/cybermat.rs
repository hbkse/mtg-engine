use crate::helpers::count;
use crate::ids::CYBERMAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Cybermat: Skulk (This creature can't be blocked by creatures with greater power.)
// Whenever this creature attacks and isn't blocked, it gets +X/+0 until end of turn, where X is the number of attacking artifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CYBERMAT, "Cybermat", "{2}", &["Robot"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::skulk())
        .with_ability(
            Ability::triggered(
                Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: count(
                        ObjectFilter::creature()
                            .with(Predicate::Type(vec![CardType::Artifact]))
                            .attacking(),
                    ),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Whenever this creature attacks and isn't blocked, it gets +X/+0 until end of turn, where X is the number of attacking artifact creatures."),
        )
}
