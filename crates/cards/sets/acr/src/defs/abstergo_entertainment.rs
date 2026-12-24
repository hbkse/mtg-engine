use crate::helpers::*;
use crate::ids::ABSTERGO_ENTERTAINMENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abstergo Entertainment: {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
// {3}, {T}, Exile Abstergo Entertainment: Return up to one target historic card from your graveyard to your hand, then exile all graveyards. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ABSTERGO_ENTERTAINMENT, "Abstergo Entertainment")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                },
                restriction: None,
                rider: None,
                persistent: false,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::ExileThis],
                vec![
                    TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().historic())
                        .optional(),
                ],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
                ]),
            )
            .with_text("{3}, {T}, Exile Abstergo Entertainment: Return up to one target historic card from your graveyard to your hand, then exile all graveyards. (Artifacts, legendaries, and Sagas are historic.)"),
        )
}
