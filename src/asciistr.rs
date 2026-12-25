// SPDX-License-Identifier: Apache-2.0
//
// Written in 2022-2026 by Dr. Maxim Orlovsky <orlovsky@ubideco.org>
//
// Copyright 2022-2026 Laboratories for Ubiquitous and Deterministic Computing,
// Institute for Distributed and Cognitive Computing (InDCS), Switzerland.
// All rights reserved.
//
// Copyright (C) 2022-2026 Dr Maxim Orlovsky.
// All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License"); you may not
// use this file except in compliance with the License. You may obtain a copy of
// the License at <http://www.apache.org/licenses/LICENSE-2.0>
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS, WITHOUT
// WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the
// License for the specific language governing permissions and limitations under
// the License.

use alloc::collections::TryReserveError;

use super::{Collection, CollectionBase, CollectionBytes, CollectionCapacity};
use crate::ascii::{AsciiCharset, AsciiString, CowAscii};

impl<C: AsciiCharset> CollectionBase for AsciiString<C, C> {
    type Item = C;

    #[inline]
    fn item_count(&self) -> usize { AsciiString::len(self) }

    #[inline]
    fn is_empty(&self) -> bool { AsciiString::is_empty(self) }

    #[inline]
    fn push(&mut self, elem: Self::Item) { AsciiString::push(self, elem) }

    #[inline]
    fn clear(&mut self) { AsciiString::clear(self) }
}

impl<C: AsciiCharset> CollectionBytes for AsciiString<C, C> {
    #[inline]
    fn byte_len(&self) -> usize { AsciiString::len(self) }

    #[inline]
    fn item_byte_len(_item: &Self::Item) -> usize { 1 }
}

impl<C: AsciiCharset> Collection for AsciiString<C, C> {
    #[inline]
    fn with_capacity(capacity: usize) -> Self { AsciiString::with_capacity(capacity) }
}

impl<C: AsciiCharset> CollectionCapacity for AsciiString<C, C> {
    type ReserveError = TryReserveError;

    #[inline]
    fn capacity(&self) -> usize { AsciiString::capacity(self) }

    #[inline]
    fn reserve(&mut self, additional: usize) { AsciiString::reserve(self, additional) }

    #[inline]
    fn try_reserve(&mut self, additional: usize) -> Result<(), Self::ReserveError> {
        AsciiString::try_reserve(self, additional)
    }
}

impl<C: AsciiCharset> CollectionBase for CowAscii<'_, C, C> {
    type Item = C;

    #[inline]
    fn item_count(&self) -> usize { CowAscii::len(self) }

    #[inline]
    fn is_empty(&self) -> bool { CowAscii::is_empty(self) }

    #[inline]
    fn push(&mut self, elem: Self::Item) { CowAscii::push(self, elem) }

    #[inline]
    fn clear(&mut self) { CowAscii::clear(self) }
}

impl<C: AsciiCharset> CollectionBytes for CowAscii<'_, C, C> {
    #[inline]
    fn byte_len(&self) -> usize { CowAscii::len(self) }

    #[inline]
    fn item_byte_len(_item: &Self::Item) -> usize { 1 }
}

impl<C: AsciiCharset> Collection for CowAscii<'_, C, C> {
    #[inline]
    fn with_capacity(capacity: usize) -> Self { CowAscii::Owned(AsciiString::with_capacity(capacity)) }
}

impl<C: AsciiCharset> CollectionCapacity for CowAscii<'_, C, C> {
    type ReserveError = TryReserveError;

    #[inline]
    fn capacity(&self) -> usize {
        match self {
            CowAscii::Borrowed(s) => s.len(),
            CowAscii::Owned(s) => s.capacity(),
        }
    }

    #[inline]
    fn reserve(&mut self, additional: usize) { self.to_mut().reserve(additional) }

    #[inline]
    fn try_reserve(&mut self, additional: usize) -> Result<(), Self::ReserveError> {
        CowAscii::try_reserve(self, additional)
    }
}
