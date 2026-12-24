use crate::helpers::*;
use crate::ids::GWYNDALA_THE_PROGENY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gwyndala, the Progeny: When Gwyndala enters, create a colorless Equipment artifact token named Neuroflux Heirloom with "Equipped creature gets +1/+1" and equip {2}. Attach it to Gwyndala.
// {2}: Each Equipment token you control becomes a copy of target Equipment you control until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GWYNDALA_THE_PROGENY,
        "Gwyndala, the Progeny",
        "{1}{U}",
        &["Vau-N'Akat", "Advisor"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("trk", token_ids::NEUROFLUX_HEIRLOOM), 1).named("created"),
            Effect::Attach {
                what: Objects::named("created"),
                to: Objects::This,
            },
        ]))
        .with_text("When Gwyndala enters, create a colorless Equipment artifact token named Neuroflux Heirloom with \"Equipped creature gets +1/+1\" and equip {2}. Attach it to Gwyndala."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Equipment").you_control(),
            )],
            Effect::BecomeCopy {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Equipment")
                        .you_control()
                        .token(true),
                ),
                of: Objects::Target(0),
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        )
        .with_text("{2}: Each Equipment token you control becomes a copy of target Equipment you control until end of turn."),
    )
}
