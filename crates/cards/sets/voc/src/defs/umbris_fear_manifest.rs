use crate::helpers::*;
use crate::ids::UMBRIS_FEAR_MANIFEST;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Umbris, Fear Manifest: Umbris gets +1/+1 for each card your opponents own in exile.
// Whenever Umbris or another Nightmare or Horror you control enters, target opponent exiles cards from the top of their library until they exile a land card.
pub fn card() -> CardDefinition {
    let exiled = || count(opponent_card_in_exile());
    CardDefinition::creature(
        UMBRIS_FEAR_MANIFEST,
        "Umbris, Fear Manifest",
        "{3}{U}{B}",
        &["Nightmare", "Horror"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: exiled(),
        toughness: exiled(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().you_control().other().any_of(vec![
                    ObjectFilter::permanent().subtype("Nightmare"),
                    ObjectFilter::permanent().subtype("Horror"),
                ]),
            ])),
            vec![TargetSpec::opponent()],
            Effect::ExileFromTopUntil {
                player: PlayerRef::Target(0),
                until: ExileUntil::Matching(
                    ObjectFilter::card_in_exile().with_type(CardType::Land),
                ),
                with_source: false,
            },
        )
        .with_text("Whenever Umbris or another Nightmare or Horror you control enters, target opponent exiles cards from the top of their library until they exile a land card."),
    )
}
