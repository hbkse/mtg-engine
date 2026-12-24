use crate::helpers::*;
use crate::ids::MYTHOS_OF_ILLUNA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Mythos of Illuna: Create a token that's a copy of target permanent. If {R}{G} was spent to cast this spell, instead create a token that's a copy of that permanent, except the token has "When this token enters, if it's a creature, it fights up to one target creature you don't control."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MYTHOS_OF_ILLUNA, "Mythos of Illuna", "{2}{U}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::if_else(
            spent_both(ManaType::Red, ManaType::Green),
            token_copy(
                Objects::Target(0),
                CopyExceptions {
                    add_abilities: vec![Ability::triggered_if(
                        Trigger::this_enters(),
                        Condition::Matches {
                            what: Objects::This,
                            filter: ObjectFilter::creature(),
                        },
                        vec![TargetSpec::object(opponents_creature()).optional()],
                        Effect::Fight {
                            a: Objects::This,
                            b: Objects::Target(0),
                        },
                    )
                    .with_text("When this token enters, if it's a creature, it fights up to one target creature you don't control.")],
                    ..Default::default()
                },
            ),
            token_copy(Objects::Target(0), CopyExceptions::default()),
        ),
    )
}
