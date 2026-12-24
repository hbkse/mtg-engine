use crate::helpers::*;
use crate::ids::DOLLHOUSE_OF_HORRORS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dollhouse of Horrors: {1}, {T}, Exile a creature card from your graveyard: Create a token that's a copy of the exiled card, except it's a 0/0 Construct artifact in addition to its other types and it has "This token gets +1/+1 for each Construct you control." It gains haste until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let constructs = || count(ObjectFilter::permanent().subtype("Construct").you_control());
    CardDefinition::artifact(DOLLHOUSE_OF_HORRORS, "Dollhouse of Horrors", "{5}").with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::ExileMatching(creature_card_in_your_graveyard()),
            ],
            vec![],
            Effect::seq(vec![
                token_copy(
                    Objects::PaidForCost,
                    CopyExceptions {
                        power_toughness: Some((0, 0)),
                        add_types: vec![CardType::Artifact],
                        add_subtypes: strings(&["Construct"]),
                        add_abilities: vec![Ability::Static(StaticAbility::ModifyPowerToughness {
                            filter: ObjectFilter::attached_self(),
                            power: constructs(),
                            toughness: constructs(),
                        })],
                        ..Default::default()
                    },
                ).named("created"),
                Effect::gain_keyword(Objects::named("created"), Haste),
            ]),
        )
        .with_text("{1}, {T}, Exile a creature card from your graveyard: Create a token that's a copy of the exiled card, except it's a 0/0 Construct artifact in addition to its other types and it has \"This token gets +1/+1 for each Construct you control.\" It gains haste until end of turn. Activate only as a sorcery."),
    )
}
