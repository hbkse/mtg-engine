use crate::ids::TEFERIS_REALM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Teferi's Realm: At the beginning of each player's upkeep, that player chooses artifact, creature, land, or non-Aura enchantment. All nontoken permanents of that type phase out. (While they're phased out, they're treated as though they don't exist. Each one phases in before its controller untaps during their next untap step.)
pub fn card() -> CardDefinition {
    let nontoken = || ObjectFilter::permanent().token(false);
    let out = |what| Effect::phase_out(Objects::Matching(what));
    CardDefinition::enchantment(TEFERIS_REALM, "Teferi's Realm", "{1}{U}{U}")
        .with_supertype(Supertype::World)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::ChosenBy {
                    chooser: PlayerRef::ActivePlayer,
                    effect: Box::new(Effect::ChoiceOf(vec![
                        out(nontoken().with_type(CardType::Artifact)).worded("Artifact"),
                        out(nontoken().with_type(CardType::Creature)).worded("Creature"),
                        out(nontoken().with_type(CardType::Land)).worded("Land"),
                        out(nontoken()
                            .with_type(CardType::Enchantment)
                            .not_subtype("Aura")).worded("Non-Aura enchantment"),
                    ])),
                },
            )
            .with_text("At the beginning of each player's upkeep, that player chooses artifact, creature, land, or non-Aura enchantment. All nontoken permanents of that type phase out."),
        )
}
