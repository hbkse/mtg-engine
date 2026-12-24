use crate::helpers::*;
use crate::ids::STORM_THE_VAULT_VAULT_OF_CATLACAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Storm the Vault: Whenever one or more creatures you control deal combat damage to a player, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// At the beginning of your end step, if you control five or more artifacts, transform Storm the Vault.
// // Vault of Catlacan: (Transforms from Storm the Vault.)
// {T}: Add one mana of any color.
// {T}: Add {U} for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        STORM_THE_VAULT_VAULT_OF_CATLACAN,
        "Storm the Vault",
        "{2}{U}{R}",
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control())
                    .by(mtg_engine_core::ability::Who::Any)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::create_tokens(token("rix", token_ids::TREASURE), 1),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, create a Treasure token."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 5),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your end step, if you control five or more artifacts, transform Storm the Vault."),
    )
    .with_back_face(
        CardDefinition::land(STORM_THE_VAULT_VAULT_OF_CATLACAN, "Vault of Catlacan")
            .legendary()
            .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
            .with_ability(mana_ability(
                vec![mtg_engine_core::ability::Cost::Tap],
                Effect::produce(ManaProduce::Per {
                    mana: ManaType::Blue,
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                }),
            )),
    )
}
