use crate::ids::LEAVE_CHANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Leave // Chance
// Leave ({1}{W}, Instant): Return any number of target permanents you own to your hand.
// Chance ({3}{R}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Discard any number of cards, then draw that many cards.
pub fn card() -> CardDefinition {
    let id = LEAVE_CHANCE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Leave", "{1}{W}").spell(
            vec![TargetSpec::object(ObjectFilter::permanent().you_own()).any_number()],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
        CardDefinition::sorcery(id, "Chance", "{3}{R}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::DiscardAnyNumber {
                        player: PlayerRef::Controller,
                        max: None,
                    }
                    .named("discarded"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("discarded"),
                    },
                ]),
            ),
    )
}
