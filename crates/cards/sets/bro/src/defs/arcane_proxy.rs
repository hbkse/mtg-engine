use crate::helpers::*;
use crate::ids::ARCANE_PROXY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Arcane Proxy: Prototype {1}{U}{U} — 2/1 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// When this creature enters, if you cast it, exile target instant or sorcery card with mana value less than or equal to this creature's power from your graveyard. Copy that card. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCANE_PROXY, "Arcane Proxy", "{7}", &["Wizard"], 4, 3)
        .also_type(CardType::Artifact)
        .with_prototype("{1}{U}{U}", 2, 1)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::YouCastIt,
                vec![TargetSpec::object(
                    instant_or_sorcery_in_your_graveyard().max_mana_value_amount(
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    ),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::cast_copy_of(Objects::named("exiled"), true),
                ]),
            )
            .with_text("When this creature enters, if you cast it, exile target instant or sorcery card with mana value less than or equal to this creature's power from your graveyard. Copy that card. You may cast the copy without paying its mana cost."),
        )
}
