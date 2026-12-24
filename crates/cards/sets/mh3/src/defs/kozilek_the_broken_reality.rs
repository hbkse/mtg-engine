use crate::helpers::*;
use crate::ids::KOZILEK_THE_BROKEN_REALITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kozilek, the Broken Reality: When you cast this spell, up to two target players each manifest two cards from their hands. For each card manifested this way, you draw a card. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// Other colorless creatures you control get +3/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOZILEK_THE_BROKEN_REALITY, "Kozilek, the Broken Reality", "{9}", &["Eldrazi"], 9, 9)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::player().up_to(Amount::Fixed(2))],
                Effect::seq(vec![
                    // Rule 701.40a: each under the control of the player
                    // manifesting it.
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachTargetPlayer,
                        effect: Box::new(Effect::ChooseCards {
                            chooser: PlayerRef::ThatPlayer,
                            from: CardSource::HandOf(PlayerRef::ThatPlayer),
                            filter: ObjectFilter::card_in_hand(),
                            min: 2,
                            max: 2,
                            destination: CardDestination::BattlefieldFaceDown(FaceDown::Manifest),
                            rest: RestDestination::Stay,
                            together: vec![],
                        }.joining("manifested")),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("manifested"),
                    },
                ]),
            )
            .with_text("When you cast this spell, up to two target players each manifest two cards from their hands. For each card manifested this way, you draw a card."),
        )
        .with_ability(Ability::anthem(creatures_you_control().colorless().other(), 3, 2))
}
