use crate::helpers::*;
use crate::ids::CITIZENS_CROWBAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Citizen's Crowbar: When this Equipment enters, create a 1/1 green and white Citizen creature token, then attach this Equipment to it.
// Equipped creature gets +1/+1 and has "{W}, {T}, Sacrifice Citizen's Crowbar: Destroy target artifact or enchantment."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CITIZENS_CROWBAR, "Citizen's Crowbar", "{1}{W}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1).named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 1/1 green and white Citizen creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        // Rule 201.5a: "Citizen's Crowbar" is the Equipment that granted the
        // ability.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![
                        mana("{W}"),
                        Cost::Tap,
                        Cost::SacrificeMatching(ObjectFilter::permanent().granting_source()),
                    ],
                    vec![TargetSpec::object(artifact_or_enchantment())],
                    Effect::Destroy(Objects::Target(0)),
                )
                .with_text("{W}, {T}, Sacrifice Citizen's Crowbar: Destroy target artifact or enchantment."),
            ),
        }))
}
