use crate::helpers::*;
use crate::ids::VAULT_101_BIRTHDAY_PARTY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Vault 101: Birthday Party: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 1/1 white Human Soldier creature token and a Food token. (A Food token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// II, III — You may put an Aura or Equipment card from your hand or graveyard onto the battlefield. If an Equipment is put onto the battlefield this way, you may attach it to a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(VAULT_101_BIRTHDAY_PARTY, "Vault 101: Birthday Party", "{3}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_together(vec![
                    Effect::create_tokens(token("pip", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
                    Effect::create_tokens(token("pip", token_ids::FOOD), 1),
                ]),
            )
            .with_text("I — Create a 1/1 white Human Soldier creature token and a Food token."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::seq(vec![
                    // Rule 303.4g: an Aura only while there's something it could
                    // enchant; which one is chosen as it enters (303.4f).
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandAndGraveyard,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .subtype("Aura")
                            .subtype("Equipment")
                            .could_enter_battlefield(ControllerFilter::You),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("put"),
                    // Rule 608.2d: nothing to choose without such a creature.
                    Effect::when(
                        Condition::All(vec![
                            Condition::Matches {
                                what: Objects::named("put"),
                                filter: ObjectFilter::permanent().subtype("Equipment"),
                            },
                            control_at_least(
                                ObjectFilter::creature().attachable_by_all(Objects::named("put")),
                                1,
                            ),
                        ]),
                        may(Effect::seq(vec![
                            Effect::choose_objects(
                                PlayerRef::Controller,
                                creatures_you_control().attachable_by_all(Objects::named("put")),
                                1,
                            )
                            .named("host"),
                            Effect::Attach {
                                what: Objects::named("put"),
                                to: Objects::named("host"),
                            },
                        ])),
                    ),
                ]),
            )
            .with_text("II, III — You may put an Aura or Equipment card from your hand or graveyard onto the battlefield. If an Equipment is put onto the battlefield this way, you may attach it to a creature you control."),
        )
}
