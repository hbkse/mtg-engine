use crate::helpers::*;
use crate::ids::QUICKSILVER_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quicksilver Dragon: Flying
// {U}: If target spell has only one target and that target is this creature, change that spell's target to another creature.
// Morph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUICKSILVER_DRAGON, "Quicksilver Dragon", "{4}{U}{U}", &["Dragon"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![TargetSpec::object(ObjectFilter::spell())],
                Effect::when(
            // Asked as it resolves (rule 608.2c).
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::spell()
                    .with_single_target()
                    .targets_only(ObjectFilter::attached_self()),
            },
            Effect::change_target_to(0, TargetFilter::Object(ObjectFilter::creature())),
        ),
            )
            .with_text("{U}: If target spell has only one target and that target is this creature, change that spell's target to another creature."),
        )
        .with_ability(Ability::morph("{4}{U}"))
}
